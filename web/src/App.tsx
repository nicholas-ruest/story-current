import { useEffect, useMemo, useRef, useState } from "react";
import { extractPdf } from "./pdfAdapter";
import { River } from "./River";
import type { StoryProject, StoryWasm } from "./types";
import { loadWasm, messageFrom, parseProject } from "./wasm";
import "./styles.css";

const STORAGE_KEY = "story-current:accepted:v1";

function downloadBundle(encoded: string, title: string) {
  const bytes = Uint8Array.from(atob(encoded.replaceAll("-", "+").replaceAll("_", "/")), (char) => char.charCodeAt(0));
  const href = URL.createObjectURL(new Blob([bytes], { type: "application/vnd.story-current" }));
  const anchor = document.createElement("a");
  anchor.href = href;
  anchor.download = `${title.toLowerCase().replaceAll(/[^a-z0-9]+/g, "-")}.story-current`;
  anchor.click();
  URL.revokeObjectURL(href);
}

function FeatureBars({ project, selectedId }: { project: StoryProject; selectedId: string | null }) {
  const passage = project.passages.find((item) => item.id === selectedId) ?? project.passages[0];
  if (passage === undefined) return null;
  const features = [
    ["Transition gap", passage.features.transition_gap],
    ["Rhythm jump", passage.features.sentence_jump],
    ["New-name load", passage.features.entity_churn],
    ["Repetition", passage.features.repetition],
  ] as const;
  return (
    <section className="focus-card" aria-live="polite">
      <div className="eyebrow">Passage focus · predicted</div>
      <h2>{passage.view_label}</h2>
      <p>{passage.explanation}</p>
      <blockquote>{passage.text}</blockquote>
      <div className="feature-grid">
        {features.map(([label, value]) => (
          <div className="feature" key={label}>
            <span>{label}</span><b>{Math.round(value * 100)}</b>
            <i style={{ "--value": value } as React.CSSProperties} />
          </div>
        ))}
      </div>
    </section>
  );
}

export default function App() {
  const [wasm, setWasm] = useState<StoryWasm>();
  const [project, setProject] = useState<StoryProject>();
  const [ready, setReady] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [status, setStatus] = useState("Loading the Rust current…");
  const [error, setError] = useState<string>();
  const [composerOpen, setComposerOpen] = useState(false);
  const [title, setTitle] = useState("Untitled current");
  const [draft, setDraft] = useState("");
  const importRef = useRef<HTMLInputElement>(null);
  const pdfRef = useRef<HTMLInputElement>(null);
  const titleRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    void loadWasm().then((runtime) => {
      setWasm(runtime);
      try {
        const saved = localStorage.getItem(STORAGE_KEY);
        if (saved === null) {
          setStatus("No accepted story yet. Open the sample or bring your own passages.");
        } else {
          const next = parseProject(runtime.import_bundle_json(saved));
          setProject(next);
          setSelectedId(next.passages[0]?.id ?? null);
          setStatus("Validated project restored locally.");
        }
        setReady(true);
      } catch (cause) {
        setError(`Rust/WASM initialization blocked: ${messageFrom(cause)}`);
        setStatus("Analysis unavailable—no JavaScript fallback is active.");
        setReady(true);
      }
    }).catch((cause: unknown) => {
      setError(`Rust/WASM initialization blocked: ${messageFrom(cause)}`);
      setStatus("Analysis unavailable—no JavaScript fallback is active.");
      setReady(true);
    });
  }, []);

  useEffect(() => {
    if (!composerOpen) return;
    titleRef.current?.focus();
    const keepFocusInDialog = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setComposerOpen(false);
        return;
      }
      if (event.key !== "Tab") return;
      const dialog = document.querySelector<HTMLElement>('[role="dialog"]');
      const focusable = Array.from(
        dialog?.querySelectorAll<HTMLElement>("button:not([disabled]), input:not([disabled]), textarea:not([disabled])") ?? [],
      );
      if (focusable.length === 0) return;
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last?.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first?.focus();
      }
    };
    window.addEventListener("keydown", keepFocusInDialog);
    return () => window.removeEventListener("keydown", keepFocusInDialog);
  }, [composerOpen]);

  const selectedIndex = useMemo(
    () => project?.passages.findIndex((passage) => passage.id === selectedId) ?? -1,
    [project, selectedId],
  );

  function accept(next: StoryProject, message: string) {
    if (wasm === undefined) return;
    const bundle = wasm.export_bundle_json(JSON.stringify(next));
    localStorage.setItem(STORAGE_KEY, bundle);
    setProject(next);
    setSelectedId(next.passages[0]?.id ?? null);
    setError(undefined);
    setStatus(message);
  }

  function analyzeDraft(sourceKind: "text" | "pdf", text = draft, acceptedTitle = title) {
    if (wasm === undefined) return;
    try {
      const next = parseProject(wasm.analyze_json(acceptedTitle, text, sourceKind, BigInt(Date.now())));
      accept(next, `Accepted ${next.passages.length} passages; previous state replaced after Rust validation.`);
      setComposerOpen(false);
    } catch (cause) {
      setError(messageFrom(cause));
      setStatus("Input rejected. The last accepted current is unchanged.");
    }
  }

  function openSeed() {
    if (wasm === undefined) return;
    try {
      accept(parseProject(wasm.seed_json()), "Seed story opened locally.");
    } catch (cause) {
      setError(messageFrom(cause));
      setStatus("Seed rejected. No accepted state was changed.");
    }
  }

  function compare() {
    if (wasm === undefined || project === undefined || selectedIndex < 0) return;
    const left = Math.min(selectedIndex, project.passages.length - 2);
    try {
      const next = parseProject(wasm.compare_swap_json(JSON.stringify(project), left));
      accept(next, `Compared passages ${left + 1} and ${left + 2}; source prose remains unchanged.`);
    } catch (cause) {
      setError(messageFrom(cause));
    }
  }

  async function onPdf(file: File | undefined) {
    if (file === undefined) return;
    try {
      setStatus("Mozilla PDF.js is extracting text locally…");
      const text = await extractPdf(file);
      const pdfTitle = file.name.replace(/\.pdf$/i, "");
      setTitle(pdfTitle);
      setDraft(text);
      analyzeDraft("pdf", text, pdfTitle);
    } catch (cause) {
      setError(messageFrom(cause));
      setStatus("PDF rejected. The last accepted current is unchanged.");
    }
  }

  async function onBundle(file: File | undefined) {
    if (file === undefined || wasm === undefined) return;
    try {
      if (file.size > 700_000) throw new Error("Story Current bundle exceeds 700 KiB.");
      const bytes = new Uint8Array(await file.arrayBuffer());
      let binary = "";
      for (const byte of bytes) binary += String.fromCharCode(byte);
      const encoded = btoa(binary).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
      accept(parseProject(wasm.import_bundle_json(encoded)), "Validated Story Current bundle imported.");
    } catch (cause) {
      setError(messageFrom(cause));
      setStatus("Bundle rejected. The last accepted current is unchanged.");
    }
  }

  if (project === undefined && !ready) {
    return <main className="loading"><div className="loader" /><h1>Story Current</h1><p>{status}</p>{error && <div role="alert">{error}</div>}</main>;
  }

  if (project === undefined) {
    return (
      <main className="empty-state">
        <div className="eyebrow">Private narrative flow · Rust/WASM ready</div>
        <h1>Your story has no current yet.</h1>
        <p>Open the six-passage sample, paste 3–40 passages, or extract a local PDF. Nothing leaves this browser.</p>
        <div><button className="primary" onClick={openSeed}>Explore the sample</button> <button onClick={() => setComposerOpen(true)}>Paste a story</button></div>
        <div role="status" className="status">{status}</div>
        {error && <div role="alert">{error}</div>}
        {composerOpen && (
          <div className="modal-backdrop"><section className="modal" role="dialog" aria-modal="true" aria-labelledby="empty-composer-title"><button className="modal-close" aria-label="Close" onClick={() => setComposerOpen(false)}>×</button><h2 id="empty-composer-title">Open a new current</h2><label>Story title<input ref={titleRef} value={title} maxLength={120} onChange={(event) => setTitle(event.target.value)} /></label><label>Passages<textarea value={draft} onChange={(event) => setDraft(event.target.value)} rows={12} /></label><button className="primary" onClick={() => analyzeDraft("text")}>Analyze in Rust</button></section></div>
        )}
      </main>
    );
  }

  const valleyCount = project.passages.filter((passage) => passage.is_valley).length;
  return (
    <div className="app-shell">
      <header>
        <a className="brand" href="#top" aria-label="Story Current home"><span>≋</span> Story Current</a>
        <nav aria-label="Project actions">
          <button onClick={() => setComposerOpen(true)}>Paste a story</button>
          <button onClick={() => pdfRef.current?.click()}>Open PDF</button>
          <button onClick={() => importRef.current?.click()}>Import</button>
          <input ref={pdfRef} hidden type="file" accept="application/pdf,.pdf" onChange={(event) => void onPdf(event.target.files?.[0])} />
          <input ref={importRef} hidden type="file" accept=".story-current" onChange={(event) => void onBundle(event.target.files?.[0])} />
        </nav>
      </header>

      <main id="top">
        <section className="hero">
          <div>
            <div className="eyebrow">Private by design · runs in your browser</div>
            <h1>Feel where your story<br /><em>changes current.</em></h1>
            <p>Explore momentum, find a passage worth rereading, and compare one small reorder—without rewriting a word.</p>
          </div>
          <div className="hero-note"><span>{valleyCount}</span><p>possible attention {valleyCount === 1 ? "valley" : "valleys"}<br />in this current</p></div>
        </section>

        <section className="story-panel" aria-labelledby="story-title">
          <div className="story-heading">
            <div><div className="eyebrow">Observed source · {project.source.source_kind.replaceAll("_", " ")}</div><h2 id="story-title">{project.title}</h2></div>
            <div className="receipt"><span>Receipt</span><code>{project.receipt.receipt_hash.slice(0, 12)}</code></div>
          </div>
          <River passages={project.passages} selectedId={selectedId} onSelect={setSelectedId} />
          <div className="legend"><span><i className="steady" /> solver-derived momentum</span><span><i className="warning" /> predicted valley hypothesis</span></div>
        </section>

        <section className="detail-grid">
          <FeatureBars project={project} selectedId={selectedId} />
          <aside className="compare-card">
            <div className="eyebrow">Bounded comparison · authored</div>
            <h2>Try one neighboring beat</h2>
            <p>Move the focused passage across its next neighbor. Rust recomputes the current; your prose is never rewritten.</p>
            <button className="primary" onClick={compare} disabled={selectedIndex < 0 || project.passages.length < 2}>Compare this bend <span>→</span></button>
            {project.comparison_swap && <p className="comparison-note">Comparing original order with passages {project.comparison_swap[0] + 1} and {project.comparison_swap[1] + 1} exchanged.</p>}
            <button className="text-button" onClick={() => wasm && downloadBundle(wasm.export_bundle_json(JSON.stringify(project)), project.title)}>Export replayable receipt</button>
          </aside>
        </section>

        <section className="trust-strip" aria-label="Evidence boundary">
          <p><b>Observed</b> your unchanged source text</p><p><b>Inferred</b> bounded cues and sparse current</p><p><b>Predicted</b> attention hypothesis</p>
        </section>
        <p className="nonclaim">{project.non_claim}</p>
        <div role="status" className="status">{status}</div>
        {error && <div role="alert" className="alert"><b>Accepted state preserved.</b> {error}<button aria-label="Dismiss error" onClick={() => setError(undefined)}>×</button></div>}
      </main>
      <footer><span>Story Current · MIT · 2026</span><span>Rust owns every cue, score, solve, validation, and receipt.</span></footer>

      {composerOpen && (
        <div className="modal-backdrop" role="presentation" onMouseDown={(event) => event.target === event.currentTarget && setComposerOpen(false)}>
          <section className="modal" role="dialog" aria-modal="true" aria-labelledby="composer-title">
            <button className="modal-close" aria-label="Close" onClick={() => setComposerOpen(false)}>×</button>
            <div className="eyebrow">Local text input</div><h2 id="composer-title">Open a new current</h2>
            <label>Story title<input ref={titleRef} value={title} maxLength={120} onChange={(event) => setTitle(event.target.value)} /></label>
            <label>Passages<textarea value={draft} onChange={(event) => setDraft(event.target.value)} placeholder="Paste 3–40 passages, separated by blank lines." rows={12} /></label>
            <p className="hint">Nothing leaves this browser. Failed input preserves the visible story.</p>
            <button className="primary" onClick={() => analyzeDraft("text")}>Analyze in Rust</button>
          </section>
        </div>
      )}
    </div>
  );
}

