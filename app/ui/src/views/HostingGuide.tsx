/** How to run a server on a rented Linux machine (a VPS), condensed from docs/linux-server.md. */
import { tr, Trans } from "../i18n";

const GUIDE = "https://github.com/jamesontucker/Loner-Strike/blob/main/docs/linux-server.md";

const PROVIDERS = () => ([
  {
    name: tr("hostingGuide:providers.oracleCloud"),
    user: "ubuntu",
    body: tr("hostingGuide:providers.shapeAmdVmStandardE2"),
  },
  {
    name: tr("hostingGuide:providers.hetznerCloud"),
    user: "root",
    body: tr("hostingGuide:providers.sharedVcpuX86CxOr"),
  },
  {
    name: "DigitalOcean",
    user: "root",
    body: tr("hostingGuide:providers.anyBasicDropletWithUbuntu"),
  },
  {
    name: tr("hostingGuide:providers.vultr"),
    user: "root",
    body: tr("hostingGuide:providers.cloudComputeAnIntelOr"),
  },
  {
    name: "AWS Lightsail",
    user: "ubuntu",
    body: tr("hostingGuide:providers.linuxUnixOsOnlyUbuntu"),
  },
]);

const TROUBLE = (): { q: string; a: string; match?: RegExp }[] => ([
  { q: tr("hostingGuide:trouble.failedToContactGameServer"), a: tr("hostingGuide:trouble.theProvidersFirewallDoesntAllow") },
  { q: tr("hostingGuide:trouble.couldntReachItOnPort"), a: tr("hostingGuide:trouble.theMachineIsOffThe"), match: /couldn't reach \S+ on port|couldn't find \S+\. check the address|can't reach (?!the app)|port 22|timed out|connection to .*(failed|dropped)|couldn't connect to/i },
  { q: tr("hostingGuide:trouble.theServerDidntAcceptThe"), a: tr("hostingGuide:trouble.wrongUserUbuntuOrRoot"), match: /didn't accept the key|key file/i },
  { q: tr("hostingGuide:trouble.theKeyHasAPassphrase"), a: tr("hostingGuide:trouble.notSupportedYetMakeA"), match: /passphrase/i },
  { q: tr("hostingGuide:trouble.theServersIdentityHasChanged"), a: tr("hostingGuide:trouble.ifYouRebuiltTheMachine"), match: /identity has changed/i },
  { q: tr("hostingGuide:trouble.theMachineIsAarch64"), a: tr("hostingGuide:trouble.itsAnArmMachineMake"), match: /aarch64|arm64|only runs on x86/i },
  { q: tr("hostingGuide:trouble.setupStoppedPartWay"), a: tr("hostingGuide:trouble.tryAgainCarriesOnWhere") },
]);

/** The troubleshooting tip that fits an SSH or setup error, if one does. */
export function troubleFor(error: string | null | undefined): { q: string; a: string } | null {
  if (!error) return null;
  return TROUBLE().find((t) => t.match?.test(error)) ?? null;
}

/** How big a machine to rent: the one table both hosting guides show. */
export function SizingTable() {
  return (
    <table className="sizing">
      <thead>
        <tr><th>{tr("hostingGuide:sizingTable.playersBotsIncluded")}</th><th>{tr("hostingGuide:sizingTable.cpu")}</th><th>{tr("hostingGuide:sizingTable.memory")}</th><th>{tr("hostingGuide:sizingTable.uploadSpeed")}</th></tr>
      </thead>
      <tbody>
        <tr><td>{tr("hostingGuide:sizingTable.upToAbout10A")}</td><td>{tr("hostingGuide:sizingTable.n1Vcpu")}</td><td>{tr("hostingGuide:sizingTable.n1Gb")}</td><td>{tr("hostingGuide:sizingTable.n5Mbps")}</td></tr>
        <tr><td>{tr("hostingGuide:sizingTable.n20To32WithBots")}</td><td>{tr("hostingGuide:sizingTable.n2Vcpu")}</td><td>{tr("hostingGuide:sizingTable.n2To4Gb")}</td><td>{tr("hostingGuide:sizingTable.n10To20Mbps")}</td></tr>
      </tbody>
    </table>
  );
}

export function HostingGuide() {
  return (
    <section className="stack-tight">
      <h3>{tr("hostingGuide:hostingGuide.runAServerOnA")}</h3>
      <p className="muted measure">
        <Trans t={tr} k="hostingGuide:hostingGuide.lonerStrikeCanSetUp" components={{ a: <a href="https://lonerstrike.com/docs#vps" target="_blank" rel="noreferrer" /> }} />
      </p>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.n1ChooseAHostAnd")}</h4>
        <SizingTable />
        <p className="muted measure">
          {tr("hostingGuide:hostingGuide.freeOracleCloudsAlwaysFree")}
        </p>
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.n2MakeAnSshKey")}</h4>
        <p className="muted">{tr("hostingGuide:hostingGuide.macInTerminal")}</p>
        <p><code>mkdir -p ~/.ssh</code></p>
        <p><code>ssh-keygen -t ed25519 -f ~/.ssh/loner-strike -N "" -C loner-strike</code></p>
        <p><code>cat ~/.ssh/loner-strike.pub</code></p>
        <p className="muted">{tr("hostingGuide:hostingGuide.windows10Or11In")}</p>
        <p><code>mkdir $HOME\.ssh -Force</code></p>
        <p><code>ssh-keygen -t ed25519 -f $HOME\.ssh\loner-strike -C loner-strike</code></p>
        <p><code>Get-Content $HOME\.ssh\loner-strike.pub</code></p>
        <p className="muted measure">
          <Trans t={tr} k="hostingGuide:hostingGuide.theLineStartingWithSsh" components={{ code: <code /> }} />
        </p>
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.n3CreateTheMachine")}</h4>
        <ol className="bring">
          <li>{tr("hostingGuide:hostingGuide.makeANewServerInstance")}</li>
          <li>{tr("hostingGuide:hostingGuide.makeSureItGetsA")}</li>
          <li>{tr("hostingGuide:hostingGuide.underSshKeysPasteThe")}</li>
          <li>{tr("hostingGuide:hostingGuide.onceItsRunningNoteIts")}</li>
        </ol>
        <div className="host-grid">
          {PROVIDERS().map((p) => (
            <div key={p.name}>
              <p><b>{p.name}</b> <span className="muted">{tr("hostingGuide:hostingGuide.user", { user: p.user })}</span></p>
              <p className="muted small-note">{p.body}</p>
            </div>
          ))}
        </div>
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.n4OpenUdp2701527020")}</h4>
        <p className="muted measure">
          {tr("hostingGuide:hostingGuide.serversOnALinuxMachine")}
        </p>
        <p className="muted measure">
          {tr("hostingGuide:hostingGuide.theAppOpensThePorts")}<code>0.0.0.0/0</code>{tr("hostingGuide:hostingGuide.leaveSshTcp22Open")}
        </p>
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.n5AddItHere")}</h4>
        <ol className="bring">
          <li>{tr("hostingGuide:hostingGuide.newServerAndPickA")}</li>
          <li><Trans t={tr} k="hostingGuide:hostingGuide.addressThePublicIpUser" components={{ code: <code />, code2: <code /> }} /></li>
          <li><Trans t={tr} k="hostingGuide:hostingGuide.sshKeyBrowseToThe" components={{ code: <code /> }} /></li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.checkTheServerItShows" components={{ code: <code /> }} />
          </li>
          <li>{tr("hostingGuide:hostingGuide.pickANameTheGame")}</li>
          <li>{tr("hostingGuide:hostingGuide.whoCanJoinListedOn")}</li>
          <li>{tr("hostingGuide:hostingGuide.makeTheServer")}</li>
        </ol>
        <p className="muted measure">
          <Trans t={tr} k="hostingGuide:hostingGuide.setupTakes5To15" components={{ code: <code />, code2: <code /> }} />
        </p>
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.n6JoinAndManageIt")}</h4>
        <p className="muted measure">
          <Trans t={tr} k="hostingGuide:hostingGuide.joinStartStopAndOpen" components={{ code: <code /> }} />
        </p>
        <p className="muted measure">
          <Trans t={tr} k="hostingGuide:hostingGuide.overSshLsctlListLsctl" components={{ code: <code />, code2: <code />, code3: <code />, code4: <code />, code5: <code />, code6: <code />, code7: <code /> }} />
        </p>
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.keepingItSafe")}</h4>
        <p className="muted measure">
          {tr("hostingGuide:hostingGuide.lonerStrikeDoesTheMachines")}
        </p>
        <ul className="muted measure">
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.yourProvidersFirewallAllowOnly" components={{ b: <b /> }} />
          </li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.yourSshKeyTheFile" components={{ b: <b />, code: <code /> }} />
          </li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.passwordLoginsKeepThemOff" components={{ b: <b /> }} />
          </li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.helpersOnlyInvitePeopleYou" components={{ b: <b /> }} />
          </li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.websiteDownloadsDiscordACloudflare" components={{ b: <b /> }} />
          </li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.aMachineThatAlreadyRuns" components={{ b: <b /> }} />
          </li>
          <li>
            <Trans t={tr} k="hostingGuide:hostingGuide.backupsBackUpServersOn" components={{ b: <b /> }} />
          </li>
        </ul>
      </div>

      <div className="panel" id="hosting-trouble">
        <h4>{tr("hostingGuide:hostingGuide.troubleshooting")}</h4>
        {TROUBLE().map((t) => (
          <p key={t.q} className="measure">
            <b>{t.q}.</b> <span className="muted">{t.a}</span>
          </p>
        ))}
      </div>

      <div className="panel">
        <h4>{tr("hostingGuide:hostingGuide.removingIt")}</h4>
        <p className="muted measure">
          {tr("hostingGuide:hostingGuide.deleteTheServerHereThat")}
        </p>
        <p className="muted small-note">
          {tr("hostingGuide:hostingGuide.theFullGuideIsOn")}
          <a href={GUIDE} target="_blank" rel="noreferrer">
            {tr("hostingGuide:hostingGuide.github")}
          </a>
          .
        </p>
      </div>
    </section>
  );
}
