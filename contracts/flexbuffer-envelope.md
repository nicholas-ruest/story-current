# Story Current FlexBuffer envelope v1

Story Current uses the official Google FlatBuffers project's **FlexBuffers** Rust runtime. FlexBuffers is schema-less, so this is a validated application contract rather than an `.fbs` schema.

The encoded map contains `schema_version: u32`, `project_json: string`, `project_sha256: string`, and `format: "google-flatbuffers-flexbuffers"`, prefixed by the application identifier `SCV1`. Rust rejects missing, extra-semantic, mismatched, corrupt, unsupported, or non-replayable state before browser state replacement.
