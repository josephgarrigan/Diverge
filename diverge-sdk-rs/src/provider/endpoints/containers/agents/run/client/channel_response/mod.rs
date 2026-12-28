//! What a caller sends back during a run, one module per kind of
//! channel the provider opens.
//!
//! [`oci_has`] says whether the caller holds the image and under
//! what name, [`oci_manifest`] and [`oci_blob`] hand it over when the
//! provider takes it from there, and [`oci_prove`] proves the caller
//! holds it; [`write_bytes`] streams the content of a file being
//! written. The rest answer the CONTAINER, relayed: [`postgres`]
//! is what its database said, [`civilization`] the server frames that
//! answer a frame of its civilization connection, and the five `mcp_*` what the caller's MCP servers
//! answered its tool calls with.

pub mod civilization;
pub mod mcp_call_tool;
pub mod mcp_list_resources;
pub mod mcp_list_tools;
pub mod mcp_notifications;
pub mod mcp_read_resource;
pub mod oci_blob;
pub mod oci_has;
pub mod oci_manifest;
pub mod oci_prove;
pub mod postgres;
pub mod write_bytes;
