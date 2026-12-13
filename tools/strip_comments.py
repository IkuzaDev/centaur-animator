"""Remove all comments from Rust sources, preserving strings and raw strings.

Handles: // line, /// doc, //! inner doc, nested /* */ blocks, "str" with
escapes, r"..." / r#"..."#, b"..." byte strings, and char literals vs
lifetimes. Comment-only lines are dropped so the file does not turn into
a field of blank lines.
"""
import sys
from pathlib import Path

def strip(src: str) -> str:
    out_lines: list[str] = []
    buf: list[str] = []
    i, n = 0, len(src)
    has_code = False

    def flush(newline: bool) -> None:
        nonlocal has_code, buf
        line = "".join(buf).rstrip()
        if line.strip() or has_code:
            out_lines.append(line)
        buf = []
        has_code = False

    while i < n:
        c = src[i]
        two = src[i:i + 2]

        if two == "//":
            i += 2
            while i < n and src[i] != "\n":
                i += 1
            continue

        if two == "/*":
            depth = 1
            i += 2
            while i < n and depth:
                if src[i:i + 2] == "/*":
                    depth += 1
                    i += 2
                elif src[i:i + 2] == "*/":
                    depth -= 1
                    i += 2
                else:
                    if src[i] == "\n":
                        flush(True)
                    i += 1
            continue

        if c == "\n":
            flush(True)
            i += 1
            continue

        if c == "r" or (c == "b" and src[i + 1:i + 2] == "r"):
            j = i + 1 if c == "r" else i + 2
            hashes = 0
            while j < n and src[j] == "#":
                hashes += 1
                j += 1
            if j < n and src[j] == '"':
                close = '"' + "#" * hashes
                end = src.find(close, j + 1)
                end = n if end < 0 else end + len(close)
                buf.append(src[i:end])
                has_code = True
                i = end
                continue

        if c == '"' or (c == "b" and src[i + 1:i + 2] == '"'):
            j = i + 1 if c == '"' else i + 2
            end = j
            while end < n:
                if src[end] == "\\":
                    end += 2
                    continue
                if src[end] == '"':
                    end += 1
                    break
                end += 1
            buf.append(src[i:end])
            has_code = True
            i = end
            continue

        if c == "'":
            nxt = src[i + 1:i + 2]
            if nxt == "\\":
                end = i + 2
                while end < n and src[end] != "'":
                    end += 1
                end += 1
                buf.append(src[i:end])
                has_code = True
                i = end
                continue
            if nxt and src[i + 2:i + 3] == "'":
                buf.append(src[i:i + 3])
                has_code = True
                i += 3
                continue
            buf.append(c)
            has_code = True
            i += 1
            continue

        buf.append(c)
        if not c.isspace():
            has_code = True
        i += 1

    flush(False)
    return "\n".join(out_lines) + "\n"

def main(root: str) -> None:
    files = 0
    saved = 0
    for p in sorted(Path(root).rglob("*.rs")):
        if "target" in p.parts:
            continue
        src = p.read_text(encoding="utf-8")
        dst = strip(src)
        if dst != src:
            p.write_text(dst, encoding="utf-8")
            saved += src.count("\n") - dst.count("\n")
            files += 1
    print(f"files rewritten: {files}  lines removed: {saved}")

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "src")
