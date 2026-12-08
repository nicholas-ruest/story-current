#![forbid(unsafe_code)]
//! Minimal API surface required by the pinned sublinear solver.

/// Preserve `env_logger::try_init` without the unreachable formatting/parser graph.
pub fn try_init() -> Result<(), log::SetLoggerError> {
    Ok(())
}
