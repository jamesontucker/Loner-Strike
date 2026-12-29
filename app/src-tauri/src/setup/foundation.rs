//! The foundation: Metamod-P, AMX Mod X (base + Counter-Strike addon) and ReGameDLL
//! (Loner-Strike's fork: the bots' changes). Dedicated servers also get REHLDS (Loner-Strike's
//! fork of the engine: voice awareness for the bots) and ReAPI.
//! Every version is the one Loner-Strike
//! is tested with, pinned by checksum.

use super::fetch;
use super::record::Record;
use super::{Ctx, TempDir};
use regex::Regex;
use std::path::Path;

pub struct Pinned {
    pub url: &'static str,
    pub sha256: &'static str,
    pub what: &'static str,
}

pub const METAMOD: Pinned = Pinned {
    url: "https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-win32.tar.xz",
    sha256: "564838d9a42032ee3bc44eeb2616896e0789c3ce8d7a033d81f3f795b67e31ed",
    what: "Metamod-P",
};
pub const AMXX_BASE: Pinned = Pinned {
    url: "https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-windows.zip",
    sha256: "ca13b474741f5f0b035507969cb853b7eac9052614402114801e21c4dc2f2ebd",
    what: "AMX Mod X",
};
pub const AMXX_CSTRIKE: Pinned = Pinned {
    url: "https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-windows.zip",
    sha256: "47f358b4dd40c0259576bbde9790442dee4b642fe31bfed0421180b81429d4aa",
    what: "AMX Mod X's Counter-Strike module",
};

/// A Linux server machine's foundation as a version of the app installed it there (the server's
/// part of setup, remote::SETUP_SH), so that a bot brain update that didn't go in on a machine is
/// put back by installing the one it had again (setup_api: sending the last good version again).
/// Found by the version the copy of the server here has in its record (setup::foundation_version()
/// as that version wrote it), never by anything read from the machine. Reunion isn't in it: it's
/// the server's own option, put in as this version has it.
pub struct LinuxFoundation {
    pub version: &'static str,
    pub mm: Pinned,
    pub amxx: Pinned,
    pub amxxcs: Pinned,
    pub rg: Pinned,
    pub rh: Pinned,
    pub reapi: Pinned,
}

const fn pin(url: &'static str, sha256: &'static str, what: &'static str) -> Pinned {
    Pinned { url, sha256, what }
}

/// Every Linux foundation a version of the app put on machines, oldest first. **A pin above that
/// changes needs a new entry here** (with the new version), and the old one stays: it's what a failed
/// update of a server that has it is put back to (the_current_linux_foundation_is_known).
pub const LINUX_FOUNDATIONS: &[LinuxFoundation] = &[
    // 1.1.0 (11eee909 + 04fb257b: its version was ReGameDLL's and ReHLDS's). Its servers got Metamod-P
    // 1.21p109's Ubuntu 24.04 build, which never started on Ubuntu 22.04 or Debian 12 (glibc 2.38):
    // the same Metamod-P in its Ubuntu 18.04 build, as 2.0 installs it, goes back in its place.
    LinuxFoundation {
        version: "11eee90904fb257b",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls25/regamedll-bin-5.30.0.814-ls25.zip", "11eee909f5fe1afab7566218bba518c8625db67198d8b9e432314687de1daef8", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls9/rehlds-bin-3.15.0.896-ls9.zip", "04fb257b6b800e62b73b72c5210891a3a2c8ebe023bf91bb70bec5bcf1648d75", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0's test cuts c7 to c10 (ReGameDLL ls30, ReHLDS ls10, Reunion 0.2.0.34)
    LinuxFoundation {
        version: "741d8ce26f32eae729745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls30/regamedll-bin-5.30.0.814-ls30.zip", "741d8ce2636f922abd06c20e99b0cc3117828fecca326674a531c1409d8ad39f", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls10/rehlds-bin-3.15.0.896-ls10.zip", "6f32eae7ae26ebb4c25f74b36de454f16b0aa47d2d3cd56b0b1f38d93f48e7c5", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0 from install 4 (ReGameDLL ls30, ReHLDS ls11: the engine answers server queries off Steam's list,
    // bots never dropped by Steam's guest kick; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "741d8ce29ba40c4829745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls30/regamedll-bin-5.30.0.814-ls30.zip", "741d8ce2636f922abd06c20e99b0cc3117828fecca326674a531c1409d8ad39f", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls11/rehlds-bin-3.15.0.896-ls11.zip", "9ba40c4882e4eb441b47925d2f7d25034805e430d8f092e31403ade9bd6f2fd2", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0's final review build (ReGameDLL ls30, ReHLDS ls12: ls11's engine, its Windows hlds.exe named
    // "Loner-Strike game server" for the firewall prompt; the Linux files are ls11's code rebuilt; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "741d8ce250118f3f29745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls30/regamedll-bin-5.30.0.814-ls30.zip", "741d8ce2636f922abd06c20e99b0cc3117828fecca326674a531c1409d8ad39f", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip", "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0 (ReGameDLL ls31: the 2.0 brain, r15 a27b751b; ReHLDS ls12; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "c73f85d150118f3f29745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls31/regamedll-bin-5.30.0.814-ls31.zip", "c73f85d1faa440218fa6113654177b963be6d747da567c63b070338e58ee685e", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip", "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0 final (ReGameDLL ls31zq: ls31 + Zombie Escape zombies passing each other at a ladder, a2c16547; ReHLDS ls12; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "e967573750118f3f29745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls31zq/regamedll-bin-5.30.0.814-ls31zq.zip", "e96757374dc1678f7d706eb5528e746cbc7517e672412c8b7e5626aebaec1f92", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip", "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0 final (ReGameDLL ls31ps: ls31zq + a person's own Tactics plans replace the built-in playbook one side at a time, be8e8c43; ReHLDS ls12; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "54b59b8e50118f3f29745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls31ps/regamedll-bin-5.30.0.814-ls31ps.zip", "54b59b8ef28afaede7d731898ac3ebad83703e40f262c277525b236ddeedf05c", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip", "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0 final (ReGameDLL ls32: ls31ps + creatures leave downed players, smoother walk/run, gate swings, biters lunge; bots out of bullets act like people; no crouch-walk in a round's first 20 s, b9b07321; ReHLDS ls12; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "99f8b0a050118f3f29745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls32/regamedll-bin-5.30.0.814-ls32.zip", "99f8b0a04f2a9e4cf2aa937a7aa4b6d85aa805be07b09a4e2e5688d04d3b4e7f", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip", "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
    // 2.0.1 (ReGameDLL ls34: ls32 + the jump links' trick jumps by the real keys, racing drivers that fight and steer, ladder and fence fixes, 128 custom weapons, be9bc390; ReHLDS ls12; Reunion 0.2.0.34)
    LinuxFoundation {
        version: "c747ba9650118f3f29745559",
        mm: pin("https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz", "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e", "Metamod-P"),
        amxx: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz", "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e", "AMX Mod X"),
        amxxcs: pin("https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz", "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808", "AMX Mod X's Counter-Strike module"),
        rg: pin("https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls34/regamedll-bin-5.30.0.814-ls34.zip", "c747ba965968d6bbe6c8d75185b1cc09e463e77c0832a3919182b6a31ea0def2", "ReGameDLL"),
        rh: pin("https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip", "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6", "ReHLDS"),
        reapi: pin("https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip", "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195", "ReAPI"),
    },
];

/// The Linux foundation a server's machine got from the version of the app whose foundation
/// version this is (its record's), if this app knows it
pub fn linux_foundation(version: &str) -> Option<&'static LinuxFoundation> {
    LINUX_FOUNDATIONS.iter().find(|f| f.version == version)
}

impl LinuxFoundation {
    /// The server's part of setup's settings for it (remote::FOUNDATION_ENV's names)
    pub fn env(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            ("MM_URL", self.mm.url), ("MM_SHA", self.mm.sha256),
            ("AMXX_URL", self.amxx.url), ("AMXX_SHA", self.amxx.sha256),
            ("AMXXCS_URL", self.amxxcs.url), ("AMXXCS_SHA", self.amxxcs.sha256),
            ("RG_URL", self.rg.url), ("RG_SHA", self.rg.sha256),
            ("RH_URL", self.rh.url), ("RH_SHA", self.rh.sha256),
            ("REAPI_URL", self.reapi.url), ("REAPI_SHA", self.reapi.sha256),
        ]
    }
}
/// Loner-Strike's fork of ReGameDLL (github.com/jamesontucker/ReGameDLL_CS, branch loner-strike)
pub const REGAMEDLL: Pinned = Pinned {
    url: "https://github.com/jamesontucker/ReGameDLL_CS/releases/download/5.30.0.814-ls34/regamedll-bin-5.30.0.814-ls34.zip",
    sha256: "c747ba965968d6bbe6c8d75185b1cc09e463e77c0832a3919182b6a31ea0def2",
    what: "ReGameDLL",
};
/// Loner-Strike's fork of ReHLDS (github.com/jamesontucker/ReHLDS, branch loner-strike): the
/// engine for dedicated servers
pub const REHLDS: Pinned = Pinned {
    url: "https://github.com/jamesontucker/ReHLDS/releases/download/3.15.0.896-ls12/rehlds-bin-3.15.0.896-ls12.zip",
    sha256: "50118f3f3533d023f5788a0c18054b0f6cf81e0b77782f7835b85ebb216d76f6",
    what: "ReHLDS",
};
pub const REAPI: Pinned = Pinned {
    url: "https://github.com/rehlds/ReAPI/releases/download/5.29.0.358/reapi-bin-5.29.0.358.zip",
    sha256: "f33a7435540bea8706db3fa948e51a85b511f5b18c383b97402a204dc5419195",
    what: "ReAPI",
};
/// Reunion (github.com/rehlds/ReUnion, GPL-3), the official release: dedicated servers let in
/// other clients (reunion.rs). Never in the player's own game.
pub const REUNION: Pinned = Pinned {
    url: "https://github.com/rehlds/ReUnion/releases/download/0.2.0.34/reunion-0.2.0.34.zip",
    sha256: "29745559cefdcaee78c847d16e3861a8981fb77afc7600a58bb1a8a57dfeb897",
    what: "Reunion",
};
#[allow(dead_code)] // (tests)
pub const METAMOD_DLL: &str = crate::gamebin::METAMOD_LIBLIST;

/// The Linux builds of the same versions (the native Linux game, and Linux servers: remote.rs).
/// Metamod is the Ubuntu 18.04 build (needs glibc 2.4) for both: the Ubuntu 24.04 build needs
/// glibc 2.38, so it fails to load on any system older than that ("version `GLIBC_2.38' not
/// found"): under Steam's runtime for the game, and on a server machine with Ubuntu 22.04 or
/// Debian 12, where the server then never started (1.0.0 to 1.1.0 put that build on servers).
pub const METAMOD_LINUX: Pinned = Pinned {
    url: "https://github.com/Bots-United/metamod-p/releases/download/v1.21p109/metamod-p-v1.21p109-linux_ubuntu1804.tar.xz",
    sha256: "3b77d804cd5687ee18a8535ec02d085e42c9d0da1c12a0683c6aeb25e88d3e1e",
    what: "Metamod-P",
};
pub const AMXX_BASE_LINUX: Pinned = Pinned {
    url: "https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-base-linux.tar.gz",
    sha256: "d82d1d65c907f358c48bdebc07e20084e7e8c4f4d0e95af275e8b43f32815c7e",
    what: "AMX Mod X",
};
pub const AMXX_CSTRIKE_LINUX: Pinned = Pinned {
    url: "https://www.amxmodx.org/amxxdrop/1.10/amxmodx-1.10.0-git5487-cstrike-linux.tar.gz",
    sha256: "6a7541a213ef71c47c1348b3457722e95669c0135c60102d5cb5a876341aa808",
    what: "AMX Mod X's Counter-Strike module",
};

use crate::gamebin::{Flavor, FLAVORS};

fn is_linux(f: &Flavor) -> bool {
    f.liblist_key == crate::gamebin::LINUX_FLAVOR.liblist_key
}

/// The downloads for one set of the game's binaries (gamebin.rs): Metamod-P, AMX Mod X base and
/// its Counter-Strike addon
fn pins(f: &Flavor) -> [&'static Pinned; 3] {
    if is_linux(f) { [&METAMOD_LINUX, &AMXX_BASE_LINUX, &AMXX_CSTRIKE_LINUX] } else { [&METAMOD, &AMXX_BASE, &AMXX_CSTRIKE] }
}

/// A sub-folder name for one set's unpacked download
fn sub_for(f: &Flavor, name: &str) -> String {
    if is_linux(f) { format!("{name}_linux") } else { name.to_string() }
}

/// AMX Mod X files a player may have customised: never replaced if present, whoever put
/// them there (plugins.ini with the player's own plugins, users.ini with admins added in the
/// game, amxx.cfg). Only missing ones come from the download; core::plugins adds Loner-Strike's
/// lines to plugins.ini.
const KEEP_IF_PRESENT: &[&str] = &["addons/amxmodx/configs/"];

/// Every file under root as (full path, '/'-separated relative path), sorted.
pub fn tree(root: &Path) -> Vec<(std::path::PathBuf, String)> {
    let mut out = Vec::new();
    for full in crate::archive::walk(root) {
        if let Ok(rel) = full.strip_prefix(root) {
            let rel = rel.to_string_lossy().replace('\\', "/");
            if rel.rsplit('/').next() == Some(".DS_Store") {
                continue;
            }
            out.push((full.clone(), rel));
        }
    }
    out
}

fn get(p: &Pinned, ctx: &Ctx, tmp: &TempDir, sub: &str) -> Result<std::path::PathBuf, String> {
    let file = fetch::download(p.url, Some(p.sha256), p.what, ctx.progress)?;
    ctx.progress.detail(&crate::i18n::Msg::new("setup.foundation.unpacking", "Unpacking {{what}}").arg("what", &p.what).en());
    fetch::unpack(&file, &tmp.0.join(sub))
}

fn need(path: std::path::PathBuf, what: &str) -> Result<std::path::PathBuf, String> {
    if path.is_file() {
        Ok(path)
    } else {
        Err(crate::i18n::Msg::new("setup.foundation.theDownloadIsMissingA", "The {{what}} download is missing a file Loner-Strike needs ({{file}}).").arg("what", &what).arg("file", &path.file_name().unwrap_or_default().to_string_lossy()).en())
    }
}

/// The KEEP_IF_PRESENT files a game has now ('/'-separated, lower case: Windows and Mac
/// folders ignore case).
fn present(game: &Path) -> Vec<String> {
    KEEP_IF_PRESENT.iter().flat_map(|k| tree(&game.join(k)).into_iter().map(move |(_, rel)| format!("{k}{rel}").to_lowercase())).collect()
}

/// A file the game already had that Loner-Strike didn't put there.
fn theirs(rec: &Record, rel: &str) -> bool {
    rec.exists(rel) && !rec.ours(rel)
}

/// Whether a file contains `needle` (to recognise ReGameDLL and Metamod builds).
fn mentions(rec: &Record, rel: &str, needle: &[u8]) -> bool {
    rec.full(rel).ok().and_then(|p| std::fs::read(p).ok()).map(|d| d.windows(needle.len()).any(|w| w == needle)).unwrap_or(false)
}

/// Downloads every foundation archive into the download cache before anything in the game is
/// changed, so a download that fails (no internet, a checksum that doesn't match) leaves the
/// game as it was instead of half updated. The steps then unpack them from the cache.
pub fn prefetch(rec: &Record, ctx: &Ctx) -> Result<(), String> {
    let mut all = vec![];
    for f in FLAVORS {
        let [mm, base, cs] = pins(f);
        if !theirs(rec, f.metamod) {
            all.push(mm);
        }
        all.extend([base, cs]);
    }
    all.push(&REGAMEDLL);
    for p in all {
        fetch::download(p.url, Some(p.sha256), p.what, ctx.progress)?;
    }
    Ok(())
}

pub fn metamod(rec: &mut Record, ctx: &Ctx, tmp: &TempDir) -> Result<(), String> {
    for f in FLAVORS {
        // a server that already runs Metamod (often Metamod-R) keeps its own
        if theirs(rec, f.metamod) {
            ctx.progress.note(&crate::i18n::Msg::new("setup.foundation.keptMetamod", "Kept the Metamod that was already there.").en());
        } else {
            let mm = get(pins(f)[0], ctx, tmp, &sub_for(f, "mm"))?;
            let mut from = need(mm.join(f.metamod), "Metamod-P")?;
            // the same release with Loner-Strike's fix, where it needs one (only that one is
            // written: an update that has it already leaves the file alone)
            if let Some(res) = f.metamod_fixed_res {
                match bundled(ctx, res) {
                    Some(fixed) => from = fixed,
                    None => ctx.progress.note(&crate::i18n::Msg::new("setup.foundation.fixedMetamodMissing", "Loner-Strike's fixed Metamod is missing from the app, so the game may crash when you start a match. Reinstalling the app should fix it.").en()),
                }
            }
            rec.copy(&from, f.metamod)?;
        }
    }
    let plugins_ini = rec.read("addons/metamod/plugins.ini").unwrap_or_default();
    if let Some(text) = add_amxx_lines(&plugins_ini) {
        rec.write("addons/metamod/plugins.ini", &text)?;
    }
    Ok(())
}

/// Metamod's plugins.ini with the line that loads AMX Mod X for each set of binaries (Metamod
/// reads the win32 lines on Windows and the linux ones on Linux), or None if it has them.
pub fn add_amxx_lines(plugins_ini: &str) -> Option<String> {
    let mut text = plugins_ini.to_string();
    for f in FLAVORS {
        let file = f.amxx_mm.rsplit('/').next().unwrap_or_default();
        if !text.to_lowercase().contains(file) {
            let sep = if text.trim().is_empty() { "" } else { "\r\n" };
            text = format!("{}{sep}{}\r\n", text.trim_end_matches(['\r', '\n']), f.amxx_mm_line);
        }
    }
    (text != plugins_ini).then_some(text)
}

pub fn amxmodx(rec: &mut Record, ctx: &Ctx, tmp: &TempDir) -> Result<(), String> {
    // what's there before this step (the Counter-Strike addon's plugins.ini still replaces the
    // base one it just put in on a first install)
    let kept = present(&rec.game);
    // (the other set first: the native one's copies of the files both have go in last)
    for f in FLAVORS.iter().rev() {
    let [_, base, cs] = pins(f);
    for (p, sub) in [(base, sub_for(f, "amxx_base")), (cs, sub_for(f, "amxx_cstrike"))] {
        let src = get(p, ctx, tmp, &sub)?;
        ctx.progress.detail(&crate::i18n::Msg::new("setup.foundation.copyingAmxx", "Copying AMX Mod X into the game").en());
        for (full, rel) in tree(&src) {
            if !rel.starts_with("addons/") {
                continue;
            }
            if kept.contains(&rel.to_lowercase()) {
                continue;
            }
            rec.copy(&full, &rel)?;
        }
    }
    }
    // Ham Sandwich with the special-bot queue fix (resources/windows/hamsandwich/README.md).
    // Without it hl.exe uses freed memory on map changes: real Windows crashes on it, Wine
    // on the Mac happens to survive it, but it's the same Windows game there, so CrossOver
    // installs get the fixed module too. The native Linux game gets the fixed .so, the one
    // Linux servers use.
    for f in FLAVORS {
        if let Some(patched) = bundled(ctx, f.ham_fixed_res) {
            rec.copy(&patched, f.ham)?;
        } else {
            ctx.progress.note(&crate::i18n::Msg::new("setup.foundation.fixedHamMissing", "Loner-Strike's fixed Ham Sandwich module is missing from the app, so the game may crash on map changes. Reinstalling the app should fix it.").en());
        }
    }
    Ok(())
}

/// A file Loner-Strike ships under its resources: the app's, or the repo's own copy in a dev build
fn bundled(ctx: &Ctx, res_rel: &str) -> Option<std::path::PathBuf> {
    // (Linux: the patched modules compiled into the app, hamguard::embedded)
    if let Some(p) = crate::hamguard::embedded(res_rel) {
        return Some(p);
    }
    let rel = Path::new(res_rel);
    let mut places = vec![ctx.res.join(rel)];
    if cfg!(debug_assertions) {
        places.push(super::repo_root().join("app/src-tauri/resources").join(rel));
    }
    places.into_iter().find(|p| p.is_file())
}

/// What server code (mp.dll) a game has, as setup sees it (QA4-CORE F4).
#[derive(Debug, PartialEq, Eq)]
pub enum ServerCode {
    /// Loner-Strike's ReGameDLL, any version (its bot cvars, `bot_ls_...`): setup puts the
    /// pinned one in, as an update
    OurBrain,
    /// another ReGameDLL (a mod pack's, the stock one) that Loner-Strike didn't put there: kept,
    /// and the player is told the bots won't have Loner-Strike's brain until it's replaced
    OtherReGameDll,
    /// the game's own (Valve's), one setup wrote, or none: replaced, the original backed up
    Replace,
}

#[allow(dead_code)] // (tests)
pub fn server_code(rec: &Record) -> ServerCode {
    server_code_of(rec, crate::gamebin::MP)
}

/// The same for one set's server code (`mp`: dlls/mp.dll or dlls/cs.so)
pub fn server_code_of(rec: &Record, mp: &str) -> ServerCode {
    if mentions(rec, mp, b"bot_ls_") {
        ServerCode::OurBrain
    } else if theirs(rec, mp) && mentions(rec, mp, b"ReGameDLL") {
        ServerCode::OtherReGameDll
    } else {
        ServerCode::Replace
    }
}

/// ReGameDLL replaces the game's own server code (mp.dll); the original is backed up. Another
/// ReGameDLL is kept (see ServerCode); Loner-Strike's own brain of any version is updated.
pub fn regamedll(rec: &mut Record, ctx: &Ctx, tmp: &TempDir) -> Result<(), String> {
    let rg = get(&REGAMEDLL, ctx, tmp, "rg")?;
    let (mut kept_other, mut updated) = (false, false);
    for f in FLAVORS {
        match server_code_of(rec, f.mp) {
            ServerCode::OtherReGameDll => kept_other = true,
            code => {
                updated |= code == ServerCode::OurBrain && !rec.ours(f.mp);
                rec.copy(&need(rg.join(f.mp_in_regamedll), "ReGameDLL")?, f.mp)?;
            }
        }
    }
    if kept_other {
        ctx.progress.note(KEPT_OTHER_REGAMEDLL);
        ctx.progress.kept_other_brain();
    }
    if updated {
        ctx.progress.note(&crate::i18n::Msg::new("setup.foundation.brainUpdated", "Updated Loner-Strike's bot brain (its ReGameDLL) to the current one. The old one is backed up.").en());
    }
    for cfg in ["game.cfg", "game_init.cfg"] {
        if !rec.exists(cfg) {
            rec.copy(&need(rg.join(crate::gamebin::NATIVE.regamedll_cfg_dir).join(cfg), "ReGameDLL")?, cfg)?;
        }
    }
    Ok(())
}

/// What in the player's game isn't Loner-Strike's and takes its bots away from it: the server
/// code (dlls/mp.dll, on Linux cs.so too) when it isn't Loner-Strike's ReGameDLL (a mod or bot
/// pack's, or the game's own put back by a Steam file check), and, in CS 1.6 (which ships no bot
/// files), a BotProfile.db or BotChatter.db a bot pack put in, which setup keeps. Nothing is
/// changed here: the app says so (Play, Mods, the health check) and offers to put Loner-Strike's
/// back (use_our_brain, core::use_our_bot_files).
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize)]
pub struct ForeignBots {
    pub brain: bool,
    pub files: Vec<String>,
}

impl ForeignBots {
    pub fn any(&self) -> bool {
        self.brain || !self.files.is_empty()
    }
}

/// The bot files CS 1.6 gets from Loner-Strike when it has none (core::bot_styles)
pub const OUR_BOT_FILES: &[&str] = &["BotProfile.db", "BotChatter.db"];

pub fn foreign_bots(game_dir: &Path) -> ForeignBots {
    let rec = Record::open(game_dir);
    let brain = rec.installed("foundation") && FLAVORS.iter().any(|f| rec.exists(f.mp) && !is_our_brain(&rec, f.mp));
    let cstrike = game_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("cstrike"));
    let files = if cstrike && rec.installed("core") { OUR_BOT_FILES.iter().filter(|f| theirs(&rec, f)).map(|f| f.to_string()).collect() } else { vec![] };
    ForeignBots { brain, files }
}

/// Whether a server code file is Loner-Strike's ReGameDLL (its bot cvars, bot_ls_...). Remembered
/// by size and time: the file is a few MB, and the app asks each time its info is loaded.
fn is_our_brain(rec: &Record, rel: &str) -> bool {
    use std::collections::HashMap;
    use std::sync::Mutex;
    type Seen = HashMap<std::path::PathBuf, (Option<std::time::SystemTime>, u64, bool)>;
    static SEEN: Mutex<Option<Seen>> = Mutex::new(None);
    let Ok(path) = rec.full(rel) else { return false };
    let meta = std::fs::metadata(&path).ok();
    let stamp = (meta.as_ref().and_then(|m| m.modified().ok()), meta.as_ref().map(|m| m.len()).unwrap_or(0));
    if let Some((t, len, ours)) = SEEN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|s| s.get(&path)) {
        if (*t, *len) == stamp {
            return *ours;
        }
    }
    let ours = mentions(rec, rel, b"bot_ls_");
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(path, (stamp.0, stamp.1, ours));
    ours
}

pub const KEPT_OTHER_REGAMEDLL: &str =
    "Kept the ReGameDLL that was already there. It isn't Loner-Strike's, so bots won't have Loner-Strike's brain until it's replaced.";
/// KEPT_OTHER_REGAMEDLL as a template the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const KEPT_OTHER_MSG: crate::i18n::Msg = crate::i18n::Msg::new("setup.foundation.keptOtherBrain", "Kept the ReGameDLL that was already there. It isn't Loner-Strike's, so bots won't have Loner-Strike's brain until it's replaced.");

/// Puts Loner-Strike's ReGameDLL in place of another one setup kept (the setup done screen's
/// "Use Loner-Strike's"): the old one is backed up, like every file setup replaces.
pub fn use_our_brain(rec: &mut Record, ctx: &Ctx, tmp: &TempDir) -> Result<(), String> {
    let rg = get(&REGAMEDLL, ctx, tmp, "rg")?;
    rec.begin("foundation");
    for f in FLAVORS {
        rec.copy(&need(rg.join(f.mp_in_regamedll), "ReGameDLL")?, f.mp)?;
    }
    rec.save()
}

/// liblist.gam with gamedll (and on Linux gamedll_linux too) pointing at Metamod, or None if it
/// already does.
pub fn point_at_metamod(lib: &str) -> Option<String> {
    let mut text = lib.to_string();
    for f in FLAVORS {
        if let Some(new) = point_key_at_metamod(&text, f.liblist_key, f.metamod_liblist) {
            text = new;
        }
    }
    (text != lib).then_some(text)
}

fn point_key_at_metamod(lib: &str, key: &str, mm: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"(?m)^{key}\s+"([^"]*)""#)).unwrap();
    match re.captures(lib) {
        None => Some(format!("{}\r\n{key} \"{mm}\"\r\n", lib.trim_end_matches(['\r', '\n']))),
        Some(c) => {
            let g = c.get(1).unwrap();
            if g.as_str().eq_ignore_ascii_case(mm) {
                None
            } else {
                Some(format!("{}{}{}", &lib[..g.start()], mm, &lib[g.end()..]))
            }
        }
    }
}

/// Points the game at Metamod.
pub fn liblist(rec: &mut Record) -> Result<(), String> {
    let lib = rec.read("liblist.gam").ok_or_else(|| no_liblist(&rec.game))?;
    if let Some(new) = point_at_metamod(&lib) {
        rec.write("liblist.gam", &new)?;
    }
    Ok(())
}

pub fn no_liblist(game: &Path) -> String {
    crate::i18n::Msg::new("setup.foundation.noLiblist", "{{path}} has no liblist.gam, so it doesn't look like a Counter-Strike folder.").arg("path", game.display()).en()
}

#[cfg(test)]
mod tests {
    /// The foundation this version puts on Linux machines is in LINUX_FOUNDATIONS, under its own
    /// version, with every pin the machine's setup gets (a pin bump without a new entry fails here),
    /// and the 1.1.0 one is still there
    #[test]
    fn the_current_linux_foundation_is_known() {
        let now = linux_foundation(&crate::setup::foundation_version()).expect("a new foundation pin needs an entry in LINUX_FOUNDATIONS (keep the old ones)");
        let env = now.env();
        for (k, v) in env.iter() {
            assert_eq!(crate::remote::FOUNDATION_ENV.iter().find(|(n, _)| n == k).map(|(_, x)| *x), Some(*v), "{k}");
        }
        assert_eq!(env.len(), crate::remote::FOUNDATION_ENV.iter().filter(|(k, _)| !k.starts_with("REU") && *k != "MIRROR").count());
        let old = linux_foundation("11eee90904fb257b").unwrap();
        assert!(old.rg.url.contains("-ls25/") && old.rh.url.contains("-ls9/") && old.mm.url.ends_with("linux_ubuntu1804.tar.xz"));
        let mut seen = std::collections::HashSet::new();
        for f in LINUX_FOUNDATIONS {
            assert!(seen.insert(f.version), "{} twice", f.version);
            for p in [&f.mm, &f.amxx, &f.amxxcs, &f.rg, &f.rh, &f.reapi] {
                assert!(p.url.starts_with("https://") && p.sha256.len() == 64 && p.sha256.chars().all(|c| c.is_ascii_hexdigit()));
            }
        }
    }

    use super::*;

    #[test]
    fn liblist_rewrite() {
        if crate::gamebin::LINUX {
            // the native Linux game reads gamedll_linux (gamedll stays as it was)
            // both lines: the native game reads gamedll_linux, Proton's Windows one gamedll
            let lib = "game \"Counter-Strike\"\r\ngamedll \"dlls\\mp.dll\"\r\ngamedll_linux \"dlls/cs.so\"\r\n";
            assert_eq!(point_at_metamod(lib).unwrap(), "game \"Counter-Strike\"\r\ngamedll \"addons\\metamod\\dlls\\metamod.dll\"\r\ngamedll_linux \"addons/metamod/dlls/metamod.so\"\r\n");
            assert_eq!(point_at_metamod(&point_at_metamod(lib).unwrap()), None);
            assert_eq!(point_at_metamod("game \"x\"\n\n").unwrap(), "game \"x\"\r\ngamedll_linux \"addons/metamod/dlls/metamod.so\"\r\ngamedll \"addons\\metamod\\dlls\\metamod.dll\"\r\n");
            let ini = add_amxx_lines("; mine\r\n").unwrap();
            assert_eq!(ini, "; mine\r\nlinux addons/amxmodx/dlls/amxmodx_mm_i386.so\r\nwin32 addons\\amxmodx\\dlls\\amxmodx_mm.dll\r\n");
            assert_eq!(add_amxx_lines(&ini), None);
            return;
        }
        let lib = "game \"Counter-Strike\"\r\ngamedll \"dlls\\mp.dll\"\r\ngamedll_linux \"dlls/cs.so\"\r\n";
        assert_eq!(
            point_at_metamod(lib).unwrap(),
            "game \"Counter-Strike\"\r\ngamedll \"addons\\metamod\\dlls\\metamod.dll\"\r\ngamedll_linux \"dlls/cs.so\"\r\n"
        );
        assert_eq!(point_at_metamod(&point_at_metamod(lib).unwrap()), None);
        assert_eq!(point_at_metamod("game \"x\"\n\n").unwrap(), "game \"x\"\r\ngamedll \"addons\\metamod\\dlls\\metamod.dll\"\r\n");
    }

    /// QA4-CORE F4 (and QA4-A's CZ trap): Loner-Strike's brain of any version is updated, another
    /// ReGameDLL is kept (and said), Valve's or one setup wrote is replaced; the same in both games
    #[test]
    fn which_server_code_is_kept() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "brain-").unwrap();
        for game in ["cstrike", "czero"] {
            let dir = root.join(game);
            std::fs::create_dir_all(dir.join("dlls")).unwrap();
            let put = |b: &[u8]| std::fs::write(dir.join(crate::gamebin::MP), b).unwrap();
            let rec = Record::open(&dir);
            put(b"MZ...ReGameDLL version: 5.30.0.841-dev...bot_ls_lines\0");
            assert_eq!(server_code(&rec), ServerCode::OurBrain, "an older Loner-Strike brain left behind: updated");
            put(b"MZ...ReGameDLL version: 5.21.0.556-dev...");
            assert_eq!(server_code(&rec), ServerCode::OtherReGameDll, "another ReGameDLL: kept");
            put(b"MZ...Counter-Strike...");
            assert_eq!(server_code(&rec), ServerCode::Replace, "Valve's own: replaced");
            // a stock ReGameDLL an earlier setup put there itself (CZ on this Mac, QA4-A): replaced
            let mut rec = Record::open(&dir);
            put(b"MZ...ReGameDLL version: 5.30.0.814-dev...");
            rec.begin("foundation");
            rec.copy(&dir.join(crate::gamebin::MP), crate::gamebin::MP).unwrap();
            assert_eq!(server_code(&rec), ServerCode::Replace, "{game}: one setup wrote, without the brain");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The done screen hears which game kept another ReGameDLL (and only once)
    #[test]
    fn a_kept_regamedll_reaches_the_done_screen() {
        let job = crate::setup::job_for_test("install", &[]);
        job.set_game_for_test("czero");
        let p: &dyn crate::setup::Progress = &*job;
        p.note(KEPT_OTHER_REGAMEDLL);
        p.kept_other_brain();
        p.kept_other_brain();
        let v = job.view();
        assert_eq!(v.other_brain, ["czero"]);
        assert!(v.notes[0].starts_with("Counter-Strike: Condition Zero: Kept the ReGameDLL") && v.notes[0].contains("won't have Loner-Strike's brain"), "{:?}", v.notes);
        assert!(serde_json::to_value(&v).unwrap()["other_brain"] == serde_json::json!(["czero"]));
        assert!(serde_json::to_value(crate::setup::JobView::idle()).unwrap().get("other_brain").is_none());
    }

    /// AMX Mod X's own configs a game already has (admins, the player's plugins) are kept on a
    /// repair: only these are skipped when the download is copied in
    #[test]
    fn existing_configs_are_kept() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "configs-").unwrap();
        let cfg = root.join("addons/amxmodx/configs");
        std::fs::create_dir_all(cfg.join("maps")).unwrap();
        std::fs::write(cfg.join("Plugins.ini"), "admin.amxx\r\n").unwrap();
        std::fs::write(cfg.join("users.ini"), "\"STEAM_0:1:2\" \"\" \"abcdefghijklmnopqrstu\" \"ce\"\r\n").unwrap();
        std::fs::write(cfg.join("maps/de_dust2.cfg"), "").unwrap();
        std::fs::create_dir_all(root.join("addons/amxmodx/plugins")).unwrap();
        std::fs::write(root.join("addons/amxmodx/plugins/admin.amxx"), "").unwrap();
        let mut kept = present(&root);
        kept.sort();
        assert_eq!(kept, ["addons/amxmodx/configs/maps/de_dust2.cfg", "addons/amxmodx/configs/plugins.ini", "addons/amxmodx/configs/users.ini"]);
        assert!(present(&root.join("nothing-here")).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A fresh install's server code is the pinned brain (ls34: 5.30.0.2771-dev): the pinned
    /// ReGameDLL through the app's own download path (mirror first, SHA-256 checked) into a
    /// scratch game, as setup's ReGameDLL step puts it in. Network:
    /// `LS_APP_DIR=<scratch> cargo test -- --ignored pinned_brain_installs`.
    #[test]
    #[ignore]
    fn pinned_brain_installs() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "brain-install-").unwrap();
        let hl = root.join("Half-Life");
        let game = hl.join("cstrike");
        std::fs::create_dir_all(game.join("dlls")).unwrap();
        std::fs::write(game.join("liblist.gam"), "game \"Counter-Strike\"\r\ngamedll \"dlls\\mp.dll\"\r\n").unwrap();
        std::fs::write(game.join("dlls/mp.dll"), b"MZ Valve's own server code").unwrap();
        let install = crate::steam::Install { hl: hl.clone(), kind: "crossover".into(), bottle: Some("Steam".into()), games: vec!["cstrike".into()], dedicated: false };
        let res = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ctx = Ctx { install: &install, res: &res, progress: &crate::setup::Quiet, store: None };
        let mut rec = Record::open(&game);
        rec.begin("foundation");
        let tmp = TempDir::new().unwrap();
        regamedll(&mut rec, &ctx, &tmp).unwrap();
        let dll = std::fs::read(game.join("dlls/mp.dll")).unwrap();
        let has = |s: &[u8]| dll.windows(s.len()).any(|w| w == s);
        assert!(has(b"5.30.0.2771-dev") && has(b"bot_ls_"), "the pinned brain");
        // 2.0's brain: r14's sniper and enemy-AWP switches and r15's caller and plan switches (mcp::debug BRAIN_CVARS)
        for cvar in [&b"bot_ls_snipe_gap"[..], b"bot_ls_awp_call", b"bot_ls_awp_lane", b"bot_ls_caller_read", b"bot_ls_plan_rotate", b"bot_ls_ze_zombie_ladder_pass", b"bot_ls_jumps", b"bot_ls_ladder_break", b"bot_ls_ride", b"bot_ls_custom_weapons"] {
            assert!(has(cvar), "{}", String::from_utf8_lossy(cvar));
        }
        assert!(REGAMEDLL.url.ends_with("regamedll-bin-5.30.0.814-ls34.zip"));
        // Valve's was backed up, and is what an uninstall puts back
        assert!(rec.ours("dlls/mp.dll"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Linux servers get the same Metamod as the Linux game: the build that loads on glibc older
    /// than 2.38 (1.0.0 to 1.1.0 put the Ubuntu 24.04 build on servers, and a server on Ubuntu
    /// 22.04 or Debian 12 never started: "Couldn't get DLL API from ... metamod.so")
    #[test]
    fn linux_servers_get_the_older_glibc_metamod() {
        let env: std::collections::HashMap<_, _> = crate::remote::FOUNDATION_ENV.iter().copied().collect();
        assert_eq!((env["MM_URL"], env["MM_SHA"]), (METAMOD_LINUX.url, METAMOD_LINUX.sha256));
        assert!(METAMOD_LINUX.url.ends_with("linux_ubuntu1804.tar.xz"), "{}", METAMOD_LINUX.url);
        // and setup says so on a machine older than what the server is made for
        assert!(crate::remote::SETUP_SH.contains("getconf GNU_LIBC_VERSION") && crate::remote::SETUP_SH.contains("Ubuntu 22.04, Debian 12 or newer"));
    }

    /// The newest glibc symbol version an ELF file asks for ("GLIBC_2.38" → (2, 38))
    fn newest_glibc(elf: &[u8]) -> (u32, u32) {
        let mut best = (0, 0);
        for (i, _) in elf.windows(8).enumerate().filter(|(_, w)| *w == b"GLIBC_2.") {
            let tail: String = elf[i + 8..].iter().take(6).take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect();
            if let Ok(minor) = tail.parse::<u32>() {
                best = best.max((2, minor));
            }
        }
        best
    }

    /// The pinned Linux Metamod itself (the mirror first, the SHA-256 checked) needs no glibc newer
    /// than Ubuntu 22.04's 2.35, the oldest a Linux server is set up on. Network:
    /// `cargo test -- --ignored pinned_linux_metamod`.
    #[test]
    #[ignore]
    fn pinned_linux_metamod_loads_on_ubuntu_22_04() {
        assert_eq!(newest_glibc(b"x\0GLIBC_2.4\0GLIBC_2.38\0GLIBC_2.3.4\0"), (2, 38));
        let file = crate::setup::fetch::download(METAMOD_LINUX.url, Some(METAMOD_LINUX.sha256), METAMOD_LINUX.what, &crate::setup::Quiet).unwrap();
        let tmp = crate::setup::TempDir::new().unwrap();
        crate::setup::fetch::unpack(&file, &tmp.0).unwrap();
        let so = std::fs::read(tmp.0.join("addons/metamod/dlls/metamod.so")).unwrap();
        assert!(newest_glibc(&so) <= (2, 35), "metamod.so needs glibc {:?}", newest_glibc(&so));
    }

    /// The pinned ReHLDS through the app's own download path (the mirror first, the SHA-256
    /// checked) has both engines in it. Network: `cargo test -- --ignored pinned_rehlds`.
    #[test]
    #[ignore]
    fn pinned_rehlds_downloads_with_both_engines() {
        let file = crate::setup::fetch::download(REHLDS.url, Some(REHLDS.sha256), REHLDS.what, &crate::setup::Quiet).unwrap();
        let tmp = crate::setup::TempDir::new().unwrap();
        crate::setup::fetch::unpack(&file, &tmp.0).unwrap();
        assert!(tmp.0.join("bin/win32/swds.dll").is_file());
        assert!(tmp.0.join("bin/linux32/engine_i486.so").is_file());
    }
}
