# Visual QA of the translations

Every page, screen and dialog in every language at three widths, checked for bad wraps,
clipped or overflowing text, overlaps, buttons growing out of their rows, truncation
without a tooltip, RTL alignment, mixed fonts and unreadable glyphs.

Languages: en (baseline), en-XA (pseudo, long), en-XB (pseudo, right to left), uk, ru,
pt-BR, de, zh-CN, tr, es, pl, lv. Widths: 1440, 1024, 390 (phone).

Method: Playwright against the Vite dev server with the API stubbed, an automatic layout
check on every screen (text clipped without a tooltip, horizontal overflow, buttons and tabs
wrapping, overlapping siblings), then the screenshots of every flagged screen and a sample of
the rest looked at by eye.

Per-area checklists (page × language × width):
- [App pages](I18N-QA-app.md): shell, Play, game pages, library, Settings, Setup, dialogs, toasts, empty and error states.
- [Servers](I18N-QA-servers.md): server list, every server tab, new server, sharing, hosting guide.
- [Tools](I18N-QA-tools.md): Tools home, every tool, map editor, Game Mode Studio.
