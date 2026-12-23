// "Edit in Bot people": from wherever you meet a bot (Bots › Memory, Play's last game, the scoreboard
// of your own game), opens Bot people › Played with on that bot with its editor open. The page reads
// the name once (sessionStorage) when it opens, and hears it (ls-people-edit) when it's open already.
import { tr } from "../../../i18n";
import { useNav } from "../../../store";

const WANT = "ls.people.edit";

export function openPeopleEditor(name: string) {
  try {
    sessionStorage.setItem("ls.people.tab", "played");
    sessionStorage.setItem(WANT, name);
  } catch {
    /* (the page then opens on its first tab) */
  }
  window.dispatchEvent(new CustomEvent<string>("ls-people-edit", { detail: name }));
  useNav.getState().go("tools", "people");
}

/** The bot the page was asked to open (taken: used once) */
export function takePeopleEdit(): string | null {
  try {
    const n = sessionStorage.getItem(WANT);
    sessionStorage.removeItem(WANT);
    return n;
  } catch {
    return null;
  }
}

/** A link that opens this bot in Bot people's editor */
export function EditInPeople({ name, className = "link inline" }: { name: string; className?: string }) {
  return (
    <button type="button" className={`${className} pp-edit-link`} title={tr("people:played.editLinkTitle", { name })} onClick={() => openPeopleEditor(name)}>
      {tr("people:played.editLink")}
    </button>
  );
}
