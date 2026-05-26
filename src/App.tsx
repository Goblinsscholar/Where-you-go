import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";

const STORAGE_KEY = "wyg-history";
const MAX_HISTORY = 10;

type Mode = "input" | "display";

function loadHistory(): string[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const items: string[] = raw ? JSON.parse(raw) : [];
    return items.filter((t) => t.trim().length > 0);
  } catch {
    return [];
  }
}

function saveHistory(text: string) {
  const history = loadHistory();
  const filtered = history.filter((t) => t !== text);
  const updated = [text, ...filtered].slice(0, MAX_HISTORY);
  localStorage.setItem(STORAGE_KEY, JSON.stringify(updated));
}

export default function App() {
  const [mode, setMode] = useState<Mode>("input");
  const [text, setText] = useState("");
  const [history, setHistory] = useState<string[]>([]);
  const [historyIndex, setHistoryIndex] = useState(-1);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const h = loadHistory();
    setHistory(h);
    // Clean up any stored empty entries
    localStorage.setItem(STORAGE_KEY, JSON.stringify(h));
  }, []);

  useEffect(() => {
    const unlisten = listen("overlay:shown", () => {
      setMode("input");
      const h = loadHistory();
      setHistory(h);
      setHistoryIndex(-1);
      setText("");
      setTimeout(() => inputRef.current?.focus(), 50);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const focusInput = useCallback(() => {
    setTimeout(() => inputRef.current?.focus(), 50);
  }, []);

  // Window-level keyboard handler — works even when no DOM element has focus
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (mode === "display" && text.trim()) {
          saveHistory(text.trim());
        }
        getCurrentWindow().hide();
        return;
      }

      // Display-mode Enter: save and return to input
      if (e.key === "Enter" && mode === "display") {
        if (text.trim()) saveHistory(text.trim());
        setMode("input");
        setHistoryIndex(-1);
        setText("");
        focusInput();
        return;
      }

      if (mode !== "input") return;

      if (e.key === "ArrowUp") {
        const h = loadHistory();
        if (historyIndex < h.length - 1) {
          e.preventDefault();
          const next = historyIndex + 1;
          setHistoryIndex(next);
          setText(h[next]!);
        }
        return;
      }

      if (e.key === "ArrowDown") {
        e.preventDefault();
        if (historyIndex > 0) {
          const h = loadHistory();
          const next = historyIndex - 1;
          setHistoryIndex(next);
          setText(h[next]!);
        } else if (historyIndex === 0) {
          setHistoryIndex(-1);
          setText("");
        }
        return;
      }

      if (e.key === "Enter" && text.trim()) {
        setMode("display");
      }
    };

    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [mode, text, historyIndex, focusInput]);

  const handleClick = () => {
    if (mode === "display") {
      if (text.trim()) saveHistory(text.trim());
      getCurrentWindow().hide();
    }
  };

  return (
    <div
      className="flex h-full w-full flex-col items-center justify-center bg-[#2563eb]"
      onClick={handleClick}
    >
      {mode === "input" ? (
        <>
          <input
            ref={inputRef}
            type="text"
            value={text}
            onChange={(e) => setText(e.target.value)}
            className="w-full bg-transparent px-8 text-center text-6xl text-white outline-none placeholder-white/40"
            placeholder="Type here..."
            autoFocus
          />
          {history.length > 1 && (
            <span className="mt-2 select-none text-sm text-white/20">
              ↕ {history.length} records
            </span>
          )}
        </>
      ) : (
        <div
          className="px-8 text-center font-bold text-white"
          style={{ fontSize: "clamp(4rem, 15vw, 15rem)", lineHeight: 1.1 }}
        >
          {text}
        </div>
      )}
    </div>
  );
}
