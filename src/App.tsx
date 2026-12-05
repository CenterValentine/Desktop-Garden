import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { copyClip, onClipCaptured, recentClips, type Clip } from "./api";
import "./App.css";

export default function App() {
  const [clips, setClips] = useState<Clip[]>([]);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const [status, setStatus] = useState<string | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLOListElement>(null);

  // Load history once, then prepend clips as the backend captures them.
  useEffect(() => {
    recentClips().then(setClips).catch((err) => setStatus(String(err)));
    const unlisten = onClipCaptured((clip) => setClips((prev) => [clip, ...prev]));
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  // Whenever the window comes forward (e.g. via the hotkey), be ready to type.
  useEffect(() => {
    const focusSearch = () => searchRef.current?.focus();
    window.addEventListener("focus", focusSearch);
    return () => window.removeEventListener("focus", focusSearch);
  }, []);

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return q ? clips.filter((clip) => clip.text.toLowerCase().includes(q)) : clips;
  }, [clips, query]);

  useEffect(() => setSelected(0), [query]);

  useEffect(() => {
    listRef.current
      ?.querySelector('[aria-selected="true"]')
      ?.scrollIntoView({ block: "nearest" });
  }, [selected]);

  async function copy(clip: Clip) {
    try {
      await copyClip(clip.id);
      setStatus("Copied. Paste with ⌘V.");
    } catch (err) {
      setStatus(String(err));
    }
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((i) => Math.min(i + 1, visible.length - 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected((i) => Math.max(i - 1, 0));
    } else if (event.key === "Enter" && visible[selected]) {
      event.preventDefault();
      copy(visible[selected]);
    } else if (event.key === "Escape") {
      setQuery("");
    }
  }

  return (
    <main className="picker" onKeyDown={onKeyDown}>
      <input
        ref={searchRef}
        className="search"
        autoFocus
        placeholder="Search clips"
        aria-label="Search clips"
        value={query}
        onChange={(e) => setQuery(e.currentTarget.value)}
      />

      {visible.length === 0 ? (
        <p className="empty">
          {clips.length === 0 ? "Copy something and it will appear here." : "No clips match."}
        </p>
      ) : (
        <ol ref={listRef} className="clips" role="listbox" aria-label="Clip history">
          {visible.map((clip, index) => (
            <li
              key={clip.id}
              role="option"
              aria-selected={index === selected}
              className="clip"
              onMouseEnter={() => setSelected(index)}
              onClick={() => copy(clip)}
            >
              <span className="clip-text">{clip.text}</span>
              <span className="clip-meta">
                {clip.sourceApp ?? "Unknown app"} · {new Date(clip.createdAt).toLocaleTimeString()}
              </span>
            </li>
          ))}
        </ol>
      )}

      <footer className="status" aria-live="polite">
        {status ?? "↑↓ to choose · Enter to copy · ⌃⌥V to show or hide"}
      </footer>
    </main>
  );
}
