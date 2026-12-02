//! The tables, made where absent.
//!
//! Every statement is `if not exists` where Postgres allows it, so
//! ensuring them again is nothing. Triggers are dropped and made again,
//! so a change to their text reaches a corpus that already has them, and
//! the two statements after the tables are a migration: a corpus made
//! before a determination had a domain gains the column, the old
//! uniqueness, and the new.

use sqlx::PgPool;

/// Every statement that makes the corpus, in order.
const STATEMENTS: &[&str] = &[
    "create table if not exists entries (
        urn text primary key,
        domain text not null,
        status text not null default 'stable',
        head_seq bigint not null default 0,
        head_hash bytea not null default ''::bytea,
        updated_at timestamptz not null default now()
    )",
    "create table if not exists revisions (
        urn text not null references entries(urn),
        seq bigint not null,
        body text not null,
        frontmatter jsonb not null default '{}'::jsonb,
        prev_hash bytea not null,
        content_hash bytea not null,
        admitted_by text not null,
        at timestamptz not null default now(),
        primary key (urn, seq)
    )",
    "create table if not exists admissions (
        id bigint generated always as identity primary key,
        urn text not null,
        seq bigint not null,
        rule_id text not null,
        rule_version integer not null,
        verdict text not null check (verdict in ('admit', 'refuse')),
        reason text,
        evidence_hash bytea,
        at timestamptz not null default now(),
        foreign key (urn, seq) references revisions(urn, seq)
    )",
    // A determination is of the corpus's domain as an entry is: one
    // subject and one question in one domain are one determination, and
    // the same subject in another domain is another's.
    "create table if not exists determinations (
        id bigint generated always as identity primary key,
        domain text not null,
        subject text not null,
        kind text not null,
        head_seq bigint not null default 0,
        head_hash bytea not null default ''::bytea,
        unique (domain, subject, kind)
    )",
    "create table if not exists receipts (
        determination_id bigint not null references determinations(id),
        seq bigint not null,
        verdict text not null check (verdict in ('allow', 'deny', 'quarantine', 'escalate', 'shadow')),
        basis text not null check (basis in ('observation', 'rule', 'review', 'expiry')),
        provisional boolean not null default false,
        desired jsonb not null default '{}'::jsonb,
        review_by timestamptz,
        expires_at timestamptz,
        approved_by text,
        prev_hash bytea not null,
        content_hash bytea not null,
        at timestamptz not null default now(),
        primary key (determination_id, seq)
    )",
    "create index if not exists revisions_by_entry on revisions (urn, seq desc)",
    "create index if not exists admissions_by_entry on admissions (urn, seq desc)",
    // The migration a corpus made before determinations had a domain
    // takes: the column, then the uniqueness the old one carried.
    "alter table determinations add column if not exists domain text not null default ''",
    "alter table determinations drop constraint if exists determinations_subject_kind_key",
    "create unique index if not exists determinations_domain_subject_kind on determinations (domain, subject, kind)",
    "create index if not exists determinations_by_domain on determinations (domain, subject, kind)",
    // The rewrite refused, and the truncate with it.
    "create or replace function corpus_refuse_rewrite() returns trigger
     language plpgsql as $$
     begin
         raise exception 'append-only: % on % refused; the ledger is revised by appending, never by rewriting',
             tg_op, tg_table_name using errcode = 'restrict_violation';
     end $$",
    "create or replace function corpus_refuse_truncate() returns trigger
     language plpgsql as $$
     begin
         raise exception 'append-only: TRUNCATE on % refused; the ledger is emptied by nothing',
             tg_table_name using errcode = 'restrict_violation';
     end $$",
    "drop trigger if exists revisions_append_only on revisions",
    "create trigger revisions_append_only before update or delete on revisions
     for each row execute function corpus_refuse_rewrite()",
    "drop trigger if exists admissions_append_only on admissions",
    "create trigger admissions_append_only before update or delete on admissions
     for each row execute function corpus_refuse_rewrite()",
    "drop trigger if exists revisions_no_truncate on revisions",
    "create trigger revisions_no_truncate before truncate on revisions
     for each statement execute function corpus_refuse_truncate()",
    "drop trigger if exists admissions_no_truncate on admissions",
    "create trigger admissions_no_truncate before truncate on admissions
     for each statement execute function corpus_refuse_truncate()",
];

/// The statements a receipt's own ledger takes, in order.
const RECEIPT_STATEMENTS: &[&str] = &[
    "drop trigger if exists receipts_append_only on receipts",
    "create trigger receipts_append_only before update or delete on receipts
     for each row execute function corpus_refuse_rewrite()",
    "drop trigger if exists receipts_no_truncate on receipts",
    "create trigger receipts_no_truncate before truncate on receipts
     for each statement execute function corpus_refuse_truncate()",
    "create index if not exists receipts_by_determination on receipts (determination_id, seq desc)",
    "create index if not exists receipts_lapsing on receipts (expires_at) where expires_at is not null",
];

/// Make every table and trigger where absent.
pub async fn ensure(pool: &PgPool) -> Result<(), sqlx::Error> {
    for statement in STATEMENTS.iter().chain(RECEIPT_STATEMENTS.iter()) {
        sqlx::query(sqlx::AssertSqlSafe(statement.to_string())).execute(pool).await?;
    }
    Ok(())
}
