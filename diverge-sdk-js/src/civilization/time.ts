// A `DateTime<Utc>` as chrono reads and writes it.

import { z } from "zod";

/** RFC 3339, as the schema's `z.iso.datetime` has already accepted it. */
const PATTERN = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})(?::(\d{2})(?:\.(\d+))?)?(?:Z|([+-])(\d{2}):?(\d{2}))$/;

/**
 * `text` as chrono writes a `DateTime<Utc>` (`SecondsFormat::AutoSi`,
 * `Z`): the same instant at `+00:00`, as chrono reads a time with an
 * offset; then no fraction for a whole second, else three digits where
 * they say it all, else six, else nine. Digits past the ninth are
 * dropped, as chrono drops them reading it. A text that is not RFC 3339
 * is handed back as it is, for the schema to have refused already.
 */
export function written(text: string): string {
  const match = PATTERN.exec(text);
  if (match === null) {
    return text;
  }
  const [, year, month, day, hour, minute, second, fraction, sign, offsetHours, offsetMinutes] = match;
  const offset = sign === undefined ? 0 : (sign === "-" ? -1 : 1) * (Number(offsetHours) * 60 + Number(offsetMinutes));
  // Set field by field, since `Date.UTC` reads a year below 100 as 19xx.
  const instant = new Date(0);
  instant.setUTCFullYear(Number(year), Number(month) - 1, Number(day));
  instant.setUTCHours(Number(hour), Number(minute) - offset, Number(second ?? "0"), 0);
  const nano = Number((fraction ?? "").slice(0, 9).padEnd(9, "0"));
  let digits: string;
  if (nano === 0) {
    digits = "";
  } else if (nano % 1_000_000 === 0) {
    digits = `.${String(nano / 1_000_000).padStart(3, "0")}`;
  } else if (nano % 1_000 === 0) {
    digits = `.${String(nano / 1_000).padStart(6, "0")}`;
  } else {
    digits = `.${String(nano).padStart(9, "0")}`;
  }
  const pad = (value: number, width = 2) => String(value).padStart(width, "0");
  return (
    `${pad(instant.getUTCFullYear(), 4)}-${pad(instant.getUTCMonth() + 1)}-${pad(instant.getUTCDate())}` +
    `T${pad(instant.getUTCHours())}:${pad(instant.getUTCMinutes())}:${pad(instant.getUTCSeconds())}${digits}Z`
  );
}

/**
 * A `chrono::DateTime<Utc>`: RFC 3339 with an offset or `Z`, read as
 * chrono reads one and written as chrono writes one — `written` applied
 * on parse, so `2026-09-21T17:04:05.5+02:00` is
 * `2026-09-21T15:04:05.500Z`.
 */
export const UtcDateTime = z.iso.datetime({ offset: true }).overwrite(written);
export type UtcDateTime = z.infer<typeof UtcDateTime>;
