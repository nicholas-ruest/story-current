# 🌊 Story Current

**See where a story loses momentum, compare one small reorder, and keep every word private.** Story Current turns 3–40 passages into an animated narrative river. It shows observed cues, a solver-derived current, and a clearly labelled attention hypothesis; it never rewrites prose or calls a remote model.

![Story river mechanism](docs/assets/story-river.svg)

## Enterprise-company integrations

| Project | Maintainer | License | Pin and exact revision | Real role and execution | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|---|
| [React](https://github.com/facebook/react) | Meta | MIT | 19.3.1 / `61aa00df822d0eb76d0362eb8b6fdd3527693efe` | Runtime interaction and accessible river in `web/src/App.tsx`, `River.tsx` | seeded/imported model renders / error boundary blocks absent root | no interactive customer workflow |
| [PDF.js](https://github.com/mozilla/pdf.js) | Mozilla | Apache-2.0 | 6.5.438 / `0a4153349dc473ba950fc17941c5ca7eda43c1de` | Local bounded PDF decode in `web/src/pdfAdapter.ts` | text extraction / malformed, encrypted, textless, >4 MiB, >24 pages rejected | no private PDF workflow |
| [FlatBuffers](https://github.com/google/flatbuffers) FlexBuffers | Google | Apache-2.0 | 25.12.19 / `03fffb25e2d777462b719cb4964249c30b19d58f` | Official schema-less FlexBuffers runtime encodes the Rust-typed versioned envelope in `src/lib.rs`; contract is documented at `contracts/flexbuffer-envelope.md` | deterministic round trip / identifier, version, hash, runtime, replay, or metric mismatch rejected | no portable deterministic restore |

## Official Ruvnet integrations

| Project | License | Pin and exact revision | Real role and execution | Tested success / rejection | Capability lost if removed |
|---|---|---|---|---|---|
| [ruv-FANN](https://github.com/ruvnet/ruv-FANN) | MIT OR Apache-2.0 | `ruv-fann-wsp-tensor-v0.1.0` / `fc575c8c6cdbd18cca92fb07ddfdcd87c60d34a8` | executes fixed 7→1 weight program in `predict_valley` | finite bounded feature inference / wrong tensor shape and non-finite input rejected | no frontier candidate or valley hypothesis |
| [sublinear-time-solver](https://github.com/ruvnet/sublinear-time-solver) | MIT OR Apache-2.0 | `v1.8.0` / `41175473700b7be65ce5e834dad12de3f20da15f` | Neumann solve of story flow in `solve_current` | diagonally-dominant solve / invalid matrix or residual >1e-6 rejected | no continuous current or reorder comparison |

The shipped application and CI use those exact git revisions. The adjacent Cargo registry disclosures are ruv-FANN `0.2.3` and sublinear `0.3.4`; because registry release `0.3.4` is yanked, `cargo package` verification truthfully resolves the compatible sublinear `0.3.5` fallback while the application remains pinned to revision `4117547`.

## How it works

![Weight program](docs/assets/weight-program.svg)

Rust splits passages, measures seven declared cues, executes the exact ruv-FANN tensor, then solves a sparse diagonally-dominant passage system. The UI renders only the Rust model. The mechanism is `O(tokens + passages × weights + iterations × nonzero edges)`.

![Accepted state](docs/assets/accepted-state.svg)

Rejected text, PDFs, and receipts leave the last accepted project untouched. The browser stores only a validated, versioned FlexBuffer receipt. Reload restores through the same Rust validator.

![Evidence split](docs/assets/evidence-split.svg)

The threshold was frozen on 12 authored synthetic calibration fixtures before 30 held-out fixtures were opened. Run `./scripts/benchmark.sh`; publication requires every threshold in `evidence/preregistration.json`.

### Captured product evidence

![Desktop Story Current workflow](docs/screenshots/desktop.png)

![Mobile Story Current workflow](docs/screenshots/mobile.png)

## Architecture

```text
local text/PDF -> bounded browser adapter -> Rust/WASM validation + features
                                             |-> ruv-FANN fixed tensor
                                             |-> sparse Neumann current
                                             `-> typed hashed FlexBuffer receipt
Rust view model -> strict TypeScript/React rendering -> SVG story river
```

See [ADR-001](docs/adr/ADR-001-story-current.md). Observed, authored, inferred, and predicted data remain separately labelled with source identity, timestamp, assumptions, revisions, decisions, and hashes.

## Setup and verification

Requirements: Rust 1.99.1 with `wasm32-unknown-unknown`, wasm-pack 0.15.1, Node 22+, npm 10+, Chrome for browser checks, ripgrep, and `xmllint` (`libxml2-utils` on Ubuntu).

```bash
npm ci
./scripts/validate.sh
npm run dev
```

The fixed validation runs format, warning-denied Clippy, all-feature tests, release/docs/package, unsafe/RustSec, frozen install, WASM, strict TypeScript, lint, unit/build/audit, contract drift, benchmark, and production E2E. CI repeats it on the candidate SHA and uploads `story-current-evidence-$SHA` before Pages deployment.

## Language inventory

Run `./scripts/language-inventory.sh`. Required result: 100% domain/backend/security/algorithm/integration logic in Rust; handwritten functional JavaScript 0; TypeScript is presentation, interaction, accessibility, tests, and thin transport only. Generated WASM bindings are reported separately.

## Privacy, security, and limits

No text leaves the browser and no analytics run. PDF and bundle limits are enforced before accepted-state replacement. Exports contain the prose itself. Browser storage is not encrypted. SHA-256 supports identity and replay, not secrecy or authorship.

The English-oriented cue set can misread poetry, sparse dialogue, multilingual prose, unusual PDF order, deliberate repetition, or genre conventions absent from the authored fixtures. The river is a reading prompt—not proof of attention, quality, originality, authorship, plagiarism, causal improvement, or commercial success.

## License

Story Current is released under the [MIT License](LICENSE). Third-party licenses remain those of their respective projects.

