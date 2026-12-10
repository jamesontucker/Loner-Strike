// Development only (share-dev.html): a Share button for every card template (the Rust side's
// samples), and a made-up clan website and panel to take pictures of, for tests/share.spec.ts.
import { useRef } from "react";
import ReactDOM from "react-dom/client";
import "../styles.css";
import { initI18n } from "../i18n";
import { ConfirmProvider, ToastProvider } from "../ui";
import samples from "../../../src-tauri/src/share/samples.json";
import type { Card } from "./cards";
import { ShareButton, SharePageButton } from "./ShareButton";

function Dev() {
  const site = useRef<HTMLDivElement>(null);
  const panel = useRef<HTMLElement>(null);
  return (
    <main className="content" style={{ padding: 24 }}>
      <h2>Share cards</h2>
      <ul className="share-dev-list" style={{ display: "flex", flexWrap: "wrap", gap: 8, listStyle: "none", padding: 0 }}>
        {Object.entries(samples as unknown as Record<string, Card>).map(([name, c]) => (
          <li key={name} data-card={name}>
            <ShareButton card={() => c} label={`Share ${name}`} />
          </li>
        ))}
      </ul>
      <section ref={panel} className="panel" style={{ padding: 16, marginTop: 16 }} aria-label="Server stats">
        <h3>My server's stats</h3>
        <p>Viper 812 kills · Moose 540 kills · Dr. Pain 311 kills</p>
        <SharePageButton target={() => panel.current} title="My server's stats" label="Share panel" />
      </section>
      <div style={{ marginTop: 16 }}>
        <SharePageButton target={() => site.current} template="clan_site" full data={{ url: "www.badhabits-clan.net", clan: { name: "Bad Habits", tag: "bH" } }} label="Share clan site" />
        <div ref={site} className="dev-site" style={{ height: 240, overflow: "auto", background: "#111", color: "#eee", marginTop: 8 }}>
          <div style={{ background: "#7c2a2a", padding: 24, fontSize: 32, fontWeight: 700 }}>BAD HABITS [bH] — WELCOME TO OUR CLAN</div>
          {Array.from({ length: 30 }, (_, i) => (
            <p key={i} style={{ margin: 12 }}>News #{30 - i}: we won again. Scrim tonight 21:00. Moose please buy armor.</p>
          ))}
        </div>
      </div>
    </main>
  );
}

void initI18n().finally(() =>
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <ToastProvider>
      <ConfirmProvider>
        <Dev />
      </ConfirmProvider>
    </ToastProvider>,
  ),
);
