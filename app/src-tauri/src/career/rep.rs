//! Reputation and HLTV spectators (CAREER-PLAN.md additions, item 4).
//!
//! - **Reputation** (career extra "rep", 0-100, from 30): wins, crowds, cups, claims answered with a
//!   demo nudge it up; a claim left unanswered or a false claim of yours nudges it down. Words:
//!   shady, unknown, respected, famous.
//! - **Viewers** for a match, cup or LAN night: the division's base crowd plus what makes it big
//!   (a derby or grudge, the top two meeting, a claim thread, your reputation, a final: the
//!   league's, a cup's or the LAN's, `is_final`; a LAN night),
//!   each part shown on the page; a close game adds a little. Kept on the night (extra "viewers").
//! - **Crowds build reputation** (1,000+: +3, +5 with a win) **and draw sponsors**: a local
//!   sponsor offers its patch and a few dollars a week to a clan below Main once its season's
//!   crowds average 800+ (a one-click offer, accepted by default).
//!
//! State: career extra "rep", "localSponsor" {who: a regional name (local_name), pays}.

use super::save::{Career, Night, Outcome};
use serde_json::{json, Value};

pub const START: i64 = 30;
pub const BIG_CROWD: u32 = 1000;
pub const SPONSOR_AVG: u32 = 800;
pub const LOCAL_PAYS: i32 = 6;
pub const LOCAL_SPONSORS: &[&str] = &["pixelCorner", "byteBarn", "cornerCafe"];

/// Local sponsors by the clan's home country (a crowd's offer below Main, a comeback after the
/// division's pulled out: money.rs): small 2004 businesses in the country's own words, fictional.
/// Proper names: every locale shows them as written (docs/i18n-context/career-names.md)
pub fn local_names(country: &str) -> &'static [&'static str] {
    match country {
        "us" => &["Frag Zone LAN Center", "Byte Shack Computers", "Main Street Pizza", "Joe's Game Exchange", "NetRunner Internet Cafe", "Pixel Pit LAN Arena", "Midwest Dial-Up & DSL", "Gamer's Den Arcade", "Ace PC Repair", "Tony's Pizzeria"],
        "ca" => &["Maple Leaf LAN", "Northern Byte Computers", "Le Cyber Café Montréal", "Polar Pizza", "Great Lakes Netcom", "Frost Zone LAN Centre", "Timberline PC Repair", "Loonie Game Exchange"],
        "uk" => &["The Byte Café Leeds", "Frag Hut LAN Centre", "Dave's PC Bits", "Northern Dial Broadband", "Pixel Palace Arcade", "Mancunian Net Café", "Gamers Corner Croydon", "Chip Shop Computers", "Tony's Kebab House"],
        "de" => &["Netzwerk Café Kiel", "LAN-Höhle Dortmund", "Pixelwerk Computer", "Bit & Byte Elektronik", "Pizzeria Da Mario Köln", "Spieleladen Kroll", "DSL Nord Online", "Zockerbude Leipzig", "PC-Doktor Hoffmann"],
        "fr" => &["Cyber Café Le Pixel", "La Taverne du Geek", "Micro Boutique Lyon", "Pizza Napoli Marseille", "Réseau Ouest ADSL", "Salle LAN Le Bunker", "Le Comptoir du Jeu", "Info Plus Lille"],
        "nl" => &["Netcafé De Pixel", "LAN-Kelder Utrecht", "Computerwinkel Bakker", "Pizzeria Bella Rotterdam", "Kabelnet Oost", "Spellenhuis Groningen", "Bitshop Eindhoven", "Gamecafé De Bunker"],
        "se" => &["Nätcafé Pixeln", "LAN-Källaren Göteborg", "Datorbutiken i Umeå", "Pizzeria Bella Malmö", "Bredband Norr", "Spelhörnan Uppsala", "Bit & Byte Data", "Spelhallen Kungen"],
        "fi" => &["Nettikahvila Pikseli", "LAN-Kellari Tampere", "Tietokoneliike Virtanen", "Pizzeria Napoli Oulu", "Kaapelinetti Itä", "Pelikauppa Lahti", "Bittiboksi", "Pelisali Turku"],
        "dk" => &["Netcafé Pixlen", "LAN-Kælderen Aarhus", "Computerbutikken Odense", "Pizzeria Bella Aalborg", "Bredbånd Nord", "Spilhjørnet København", "Bit & Byte Data", "Spillehal Vesterbro"],
        "es" => &["Cibercafé El Píxel", "Sala LAN La Cueva", "Informática Martínez", "Pizzería Napoli Valencia", "ADSL Norte", "Tienda de Juegos Bilbao", "Bits y Bytes Sevilla", "Ciber Zona Madrid"],
        "br" => &["Lan House Pixel", "Lan House do Zé", "Info Center Campinas", "Pizzaria Bella Napoli", "Discada Sul Internet", "Games & Cia Curitiba", "Micro Byte Informática", "Cyber Point Recife"],
        "ar" => &["Cyber El Rincón", "Ciber Zona Rosario", "Computación Pérez", "Pizzería La Esquina", "Locutorio y Cyber Ramos", "Videojuegos El Palacio", "Banda Ancha del Plata", "Cyber Mate Palermo"],
        "cl" => &["Cíber Valparaíso", "Cyber La Picada", "Computación Muñoz", "Pizzería Los Andes", "Banda Ancha Andina", "Juegos El Portal", "Cyber Zona Ñuñoa", "Servicio Técnico Rojas"],
        "pl" => &["Kafejka Piksel", "Klub LAN Piwnica", "Sklep Komputerowy Bajt", "Pizzeria Napoli Kraków", "Osiedlowa Sieć Net", "Gry i Konsole Łódź", "Serwis PC Kowalski", "Kafejka Internetowa Orbita"],
        "ru" => &["Компьютерный клуб «Орбита»", "Клуб «Бункер»", "Компьютерный салон «Байт»", "Пиццерия «Неаполь»", "Домашняя сеть «Квартал»", "Магазин «Мир игр»", "Интернет-кафе «Пиксель»", "Ремонт ПК «Мастер»"],
        "ua" => &["Комп'ютерний клуб «Орбіта»", "Клуб «Підвал»", "Комп'ютерний салон «Байт»", "Піцерія «Неаполь»", "Домашня мережа «Квартал»", "Магазин «Світ ігор»", "Інтернет-кафе «Піксель»", "Сервіс ПК «Майстер»"],
        "kr" => &["PC방 별빛", "PC방 은하수", "PC방 번개", "용산 대박컴퓨터", "치킨나라", "하나 게임랜드", "피자 마을", "PC방 스타존"],
        "cn" => &["星光网吧", "极速网吧", "飞龙网吧", "大鹏电脑城", "老王拉面", "天天游戏城", "蓝天宽带", "小李装机"],
        "jp" => &["ネットカフェ ピクセル", "まんが喫茶 ひまわり", "PCショップ ビット堂", "パーツ館 ぴこ", "ゲームショップ 星屋", "ピザハウス ナポリ", "サクラ回線", "ネットルーム 北斗"],
        "za" => &["Joburg LAN Lounge", "Braai & Byte Cafe", "Cape Cyber Corner", "Durban PC Warehouse", "Highveld Dial-Up", "Gamers Kraal", "Mzansi Net Café", "Pretoria Pizza Palace"],
        "tr" => &["Pixel İnternet Kafe", "Kral Net Cafe", "Bilgisayar Dünyası Ankara", "Pizza Napoli Kadıköy", "Anadolu ADSL", "Oyun Evi İzmir", "Bit Bilgisayar", "Şimşek Net Cafe"],
        "eg" => &["Cairo Cyber Corner", "سايبر الفراعنة", "Alexandria PC Center", "Pizza Roma Heliopolis", "Nile Dial-Up", "Game Zone Mohandessin", "Delta Computer Shop", "مقهى النيل للإنترنت"],
        "au" => &["Bondi LAN Bunker", "Outback Bytes", "Brissy Net Cafe", "Dial-Up Down Under", "Fair Dinkum PCs", "Gamers HQ Parramatta", "Southern Cross Pizza", "Perth Cyber Lounge"],
        "nz" => &["Kiwi LAN Den", "Aotearoa Net Cafe", "Wellington PC Shack", "Pavlova Pizza", "Southern Alps Broadband", "Gamezone Christchurch", "Kea Computers", "Auckland Cyber Lounge"],
        _ => &[],
    }
}

/// A local sponsor's name for this career and clan: from the clan's country, else its region's
/// first country, else LOCAL_SPONSORS (older names, shown through the page's sponsor texts). The
/// same career, clan and `key` always give the same one.
pub fn local_name(c: &Career, key: &str) -> String {
    let region = super::regions::home(c);
    let pool = Some(local_names(&c.clan.region))
        .filter(|p| !p.is_empty())
        .or_else(|| super::regions::REGIONS.iter().find(|r| r.id == region).and_then(|r| r.countries.first()).map(|cc| local_names(cc)).filter(|p| !p.is_empty()))
        .unwrap_or(LOCAL_SPONSORS);
    let mut h: u32 = 2166136261;
    for b in c.id.bytes().chain(c.clan.id.bytes()).chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    pool[h as usize % pool.len()].to_string()
}

/// The Latin-letter form of a regional name, for what's drawn with the bundled Latin fonts (the
/// in-game LAN banners, feel/art.rs): same order as local_names; None where it's already Latin
fn local_latin(country: &str) -> Option<&'static [&'static str]> {
    Some(match country {
        "ru" => &["Orbita Computer Club", "Bunker Club", "Bait Computer Salon", "Neapol Pizzeria", "Kvartal Home Network", "Mir Igr Games", "Piksel Internet Cafe", "Master PC Repair"],
        "ua" => &["Orbita Computer Club", "Pidval Club", "Bait Computer Salon", "Neapol Pizzeria", "Kvartal Home Network", "Svit Igor Games", "Piksel Internet Cafe", "Maister PC Service"],
        "kr" => &["Byeolbit PC Bang", "Eunhasu PC Bang", "Beongae PC Bang", "Yongsan Daebak Computer", "Chicken Nara", "Hana Game Land", "Pizza Maeul", "Star Zone PC Bang"],
        "cn" => &["Xingguang Net Bar", "Jisu Net Bar", "Feilong Net Bar", "Dapeng Computer City", "Lao Wang Lamian", "Tiantian Game City", "Lantian Broadband", "Xiao Li PC Builds"],
        "jp" => &["Net Cafe Pixel", "Manga Kissa Himawari", "PC Shop Bitto-do", "Parts-kan Piko", "Game Shop Hoshiya", "Pizza House Napoli", "Sakura Kaisen", "Net Room Hokuto"],
        "eg" => &["Cairo Cyber Corner", "Cyber El Faraena", "Alexandria PC Center", "Pizza Roma Heliopolis", "Nile Dial-Up", "Game Zone Mohandessin", "Delta Computer Shop", "Nile Internet Cafe"],
        _ => return None,
    })
}

/// A local sponsor's name for an in-game banner: in Latin letters (the bundled fonts have no
/// Cyrillic, Hangul, Han, kana or Arabic), else as local_display gives it
pub fn banner_name(who: &str) -> String {
    for cc in ["ru", "ua", "kr", "cn", "jp", "eg"] {
        if let (Some(i), Some(latin)) = (local_names(cc).iter().position(|n| *n == who), local_latin(cc)) {
            return latin[i].to_string();
        }
    }
    local_display(who)
}

/// A local sponsor's name to write in a line: the older LOCAL_SPONSORS keys by their English name
pub fn local_display(who: &str) -> String {
    match who {
        "pixelCorner" => "Pixel Corner LAN Cafe".into(),
        "byteBarn" => "Byte Barn Hardware".into(),
        "cornerCafe" => "The Corner Cafe".into(),
        w => w.into(),
    }
}

pub fn rep(c: &Career) -> i64 {
    c.extra.get("rep").and_then(|v| v.as_i64()).unwrap_or(START).clamp(0, 100)
}

pub fn add(c: &mut Career, by: i64) {
    let r = (rep(c) + by).clamp(0, 100);
    c.extra.insert("rep".into(), json!(r));
}

pub fn word(c: &Career) -> &'static str {
    match rep(c) {
        r if r < 20 => "shady",
        r if r < 45 => "unknown",
        r if r < 70 => "respected",
        _ => "famous",
    }
}

/// A crowd that builds reputation in the division: 1000, or four times an ordinary night's crowd
/// where that's less (Open's 120 a night never came near 1000; K-31)
pub fn big_crowd(div: &str) -> u32 {
    BIG_CROWD.min(base(div) * 4)
}

/// The season's average crowd that draws a local sponsor: three times the division's ordinary
/// night (Open: 360; 800 was out of reach there, where local sponsors are; K-31)
pub fn sponsor_avg(div: &str) -> u32 {
    SPONSOR_AVG.min(base(div) * 3)
}

fn base(div: &str) -> u32 {
    match div {
        "main" => 300,
        "premier" => 700,
        "invite" => 1500,
        _ => 120,
    }
}

/// A final (review item 8: before, only a LAN night ever got the final's crowd, as nothing set
/// extra "final"): the league's playoff final (night "final"), a weekend or regional cup's final
/// (stage "final"), the World Cyber Gathering's final games ("lan_final_<game>"). Read from the
/// night itself, so an older save's finals count too; extra "final" still marks one.
pub fn is_final(n: &Night) -> bool {
    n.extra.get("final").and_then(|v| v.as_bool()).unwrap_or(false)
        || (n.kind == "match" && n.id == "final")
        || (n.kind == super::cups::KIND && n.extra.get("stage").and_then(|v| v.as_str()) == Some("final"))
        || (n.kind == "lan" && n.id.starts_with("lan_final_"))
}

/// Who'd watch a night, and why (parts as page keys and amounts). `o` adds the closeness bonus
/// once the score is known.
pub fn viewers(c: &Career, n: &Night, o: Option<&Outcome>) -> (u32, Vec<(String, u32)>) {
    if !matches!(n.kind.as_str(), "match" | "cup" | "lan") {
        return (0, vec![]);
    }
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    let b = base(&div);
    let mut parts = vec![("base".to_string(), b)];
    match super::rivalry::label(c, &n.vs) {
        "grudge" => parts.push(("grudge".into(), b * 3)),
        "derby" => parts.push(("derby".into(), b * 2)),
        _ => {}
    }
    if let Some(s) = c.league.as_ref() {
        let t = super::league::standings(&s.clans, &s.fixtures);
        let top: Vec<&str> = t.iter().take(2).map(|r| r.clan.as_str()).collect();
        if t.iter().any(|r| r.played > 0) && top.contains(&c.clan.id.as_str()) && top.contains(&n.vs.as_str()) {
            parts.push(("topTwo".into(), b * 2));
        }
    }
    if super::accuse::open_against(c).is_some() {
        parts.push(("claim".into(), b + b / 2));
    }
    let r = rep(c);
    if r >= 45 {
        parts.push(("rep".into(), (r as u32 - 30) * b / 60));
    }
    // (a final draws the crowd: the league's, a cup's, the World Cyber Gathering's; any LAN night
    // draws the same, as its own part)
    if is_final(n) {
        parts.push(("final".into(), b * 2));
    } else if n.kind == "lan" {
        parts.push(("lan".into(), b * 2));
    }
    if n.kind == "cup" {
        parts[0].1 = b / 3;
    }
    if let Some(o) = o {
        if (o.score[0] as i64 - o.score[1] as i64).abs() <= 3 {
            parts.push(("close".into(), b / 2));
        }
    }
    (parts.iter().map(|p| p.1).sum(), parts)
}

/// After a night: its crowd kept, reputation from the result and the crowd; maybe a sponsor's
/// offer (returns true when one should be asked)
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) -> bool {
    let (v, parts) = viewers(c, n, Some(o));
    if v == 0 {
        return false;
    }
    if let Some(x) = c.night_mut(&n.id) {
        x.extra.insert("viewers".into(), json!(v));
        x.extra.insert("viewersWhy".into(), json!(parts));
    }
    let won = o.score[0] > o.score[1];
    if won {
        add(c, 1);
    }
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    if v >= big_crowd(&div) {
        add(c, if won { 5 } else { 3 });
    }
    // a local sponsor notices a clan below Main with big crowds
    super::money::sponsor(&div).is_none() && local_sponsor(c).is_none() && c.extra.get("sponsorAsked").is_none() && season_avg(c) >= sponsor_avg(&div)
}

/// The average crowd of this season's nights so far
pub fn season_avg(c: &Career) -> u32 {
    let v: Vec<u64> = c.nights.iter().filter(|n| n.state == "done").filter_map(|n| n.extra.get("viewers").and_then(|v| v.as_u64())).collect();
    if v.len() < 2 {
        return 0;
    }
    (v.iter().sum::<u64>() / v.len() as u64) as u32
}

pub fn local_sponsor(c: &Career) -> Option<String> {
    c.extra.get("localSponsor").and_then(|s| s["who"].as_str()).map(String::from)
}

/// The sponsor's offer answered: 0 yes (default), 1 no thanks
pub fn sponsor_answered(c: &mut Career, choice: usize) {
    c.extra.insert("sponsorAsked".into(), json!(c.week));
    if choice == 0 {
        let who = local_name(c, "localSponsor");
        c.extra.insert("localSponsor".into(), json!({"who": who, "pays": LOCAL_PAYS}));
        super::looks::sync_sponsor(c);
    }
}

/// A match week's local sponsor money (money.rs calls it); leaves at Main, where a real one comes
pub fn local_pay(c: &mut Career) -> Option<(String, i32)> {
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    if super::money::sponsor(&div).is_some() {
        c.extra.remove("localSponsor");
        return None;
    }
    let s = c.extra.get("localSponsor")?.clone();
    let pays = super::length::per_week(c, s["pays"].as_i64().unwrap_or(LOCAL_PAYS as i64) as i32);
    c.fund += pays;
    Some((s["who"].as_str().unwrap_or("").to_string(), pays))
}

pub fn view(c: &Career) -> Value {
    let next = c.next_night().cloned();
    let expected = next.as_ref().map(|n| viewers(c, n, None)).filter(|v| v.0 > 0).map(|(v, p)| json!({"night": next.as_ref().map(|n| n.id.clone()), "viewers": v, "why": p}));
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    json!({"rep": rep(c), "word": word(c), "expected": expected, "seasonAvg": season_avg(c), "localSponsor": c.extra.get("localSponsor").cloned(), "bigCrowd": big_crowd(&div), "sponsorAvg": sponsor_avg(&div)})
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review item 8: the final's crowd for the league's and the cups' finals too (before: only LAN
    /// nights, as nothing set extra "final"); a LAN night keeps its crowd as its own part
    #[test]
    fn a_final_draws_the_crowd() {
        let mut c = crate::career::new_career("rep-final", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        // the season played to its playoff final, as the calendar makes it
        for _ in 0..12 {
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            if n.id == "final" {
                break;
            }
            let o = Outcome { score: [16, 5], how: "play".into(), ..Default::default() };
            c.night_mut(&n.id).unwrap().state = "done".into();
            super::super::season::after_my_night(&mut c, &n, &o);
        }
        let fin = c.night("final").expect("the league final's night").clone();
        let b = base("open");
        let has = |n: &Night, k: &str| viewers(&c, n, None).1.iter().any(|p| p.0 == k && p.1 == b * 2);
        assert!(is_final(&fin) && has(&fin, "final"), "the league final");
        let week = c.nights.iter().find(|n| n.id == "w1").unwrap().clone();
        assert!(!is_final(&week) && !has(&week, "final"), "a league week isn't");
        // a cup's final (regional or weekend: stage final), not its semi
        let mut cup = Night { id: super::super::regions::NIGHT_FINAL.into(), kind: super::super::cups::KIND.into(), vs: fin.vs.clone(), ..Default::default() };
        cup.extra.insert("stage".into(), json!("final"));
        assert!(viewers(&c, &cup, None).1.iter().any(|p| p.0 == "final"));
        cup.extra.insert("stage".into(), json!("semi"));
        assert!(!viewers(&c, &cup, None).1.iter().any(|p| p.0 == "final"));
        // the LAN: every night its crowd ("lan"), the final as a final
        let lan = |id: &str| Night { id: id.into(), kind: "lan".into(), vs: fin.vs.clone(), ..Default::default() };
        assert!(has(&lan("lan_g1"), "lan") && !has(&lan("lan_g1"), "final"));
        assert!(has(&lan("lan_final_1"), "final") && !has(&lan("lan_final_1"), "lan"));
    }

    #[test]
    fn crowds_grow_with_rivalry_and_build_reputation() {
        let mut c = crate::career::new_career("rep1", "cstrike", 1);
        let vs = c.others.first().unwrap().id.clone();
        let n = Night { id: "w9".into(), kind: "match".into(), vs: vs.clone(), ..Default::default() };
        let (plain, _) = viewers(&c, &n, None);
        assert!(plain > 0);
        super::super::rivalry::add(&mut c, &vs, 45, "");
        let (derby, parts) = viewers(&c, &n, None);
        assert!(derby >= plain * 3 && parts.iter().any(|p| p.0 == "derby"));
        assert_eq!(viewers(&c, &Night { kind: "scrim".into(), ..n.clone() }, None).0, 0);
        // a big crowd and a win: reputation
        super::super::rivalry::add(&mut c, &vs, 40, "");
        c.extra.insert("rep".into(), json!(90));
        let r0 = rep(&c);
        c.nights.push(n.clone());
        let o = Outcome { score: [16, 14], ..Default::default() };
        after_night(&mut c, &n, &o);
        assert!(c.night("w9").unwrap().extra["viewers"].as_u64().unwrap() >= big_crowd("open") as u64 || rep(&c) == r0 + 1);
        // (K-31: in reach in Open, where the local sponsors are; the rest as before)
        assert_eq!((big_crowd("open"), sponsor_avg("open"), big_crowd("main"), big_crowd("invite")), (480, 360, 1000, 1000));
        // the local sponsor: offered, accepted, paid weekly, patch on
        sponsor_answered(&mut c, 0);
        assert!(local_sponsor(&c).is_some());
        let f = c.fund;
        assert_eq!(local_pay(&mut c).map(|x| x.1), Some(LOCAL_PAYS));
        assert_eq!(c.fund, f + LOCAL_PAYS);
        assert!(c.extra["looks"].to_string().contains("sponsor_patch"));
    }

    /// The owner's regional names: a local sponsor comes from the clan's country (Korea: a PC방,
    /// Germany: a German shop), the same one every time for the same career and clan, the region's
    /// first country when the clan's has none, the older three when nothing's known
    #[test]
    fn local_sponsors_are_regional_and_stable() {
        let mut c = super::super::new_career("c-local", "cstrike", 1);
        for cc in ["us", "ca", "uk", "de", "fr", "nl", "se", "fi", "dk", "es", "br", "ar", "cl", "pl", "ru", "ua", "kr", "cn", "jp", "za", "tr", "eg", "au", "nz"] {
            let pool = local_names(cc);
            assert!((8..=12).contains(&pool.len()), "{cc}: {}", pool.len());
            c.clan.region = cc.into();
            let who = local_name(&c, "localSponsor");
            assert!(pool.contains(&who.as_str()), "{cc}: {who}");
            assert_eq!(local_name(&c, "localSponsor"), who, "stable");
            // (the week doesn't change it; the Career id and clan pick it)
            c.week += 3;
            assert_eq!(local_name(&c, "localSponsor"), who);
        }
        c.clan.region = "kr".into();
        let kr = local_name(&c, "localSponsor");
        assert!(local_names("kr").contains(&kr.as_str()));
        // every region's own countries have names
        for r in super::super::regions::REGIONS {
            for cc in r.countries {
                assert!(!local_names(cc).is_empty(), "{cc}");
            }
        }
        // another career can draw another name; the same id the same one
        let picks: std::collections::BTreeSet<String> = (0..20).map(|i| {
            let mut o = super::super::new_career(&format!("c-local-{i}"), "cstrike", 1);
            o.clan.region = "de".into();
            local_name(&o, "localSponsor")
        }).collect();
        assert!(picks.len() > 1, "{picks:?}");
        // a country with no list: the home region's first country, else the older three
        c.clan.region = "zz".into();
        super::super::regions::set_home(&mut c, "as");
        assert!(local_names("kr").contains(&local_name(&c, "x").as_str()));
        // the accepted offer stores the regional name; the patch and the banner show it
        c.clan.region = "se".into();
        sponsor_answered(&mut c, 0);
        let who = local_sponsor(&c).unwrap();
        assert!(local_names("se").contains(&who.as_str()), "{who}");
        assert_eq!(local_display(&who), who);
        assert_eq!(local_display("pixelCorner"), "Pixel Corner LAN Cafe");
        // (the in-game banner: Latin letters, one for each name)
        for cc in ["ru", "ua", "kr", "cn", "jp", "eg"] {
            assert_eq!(local_latin(cc).map(|l| l.len()), Some(local_names(cc).len()), "{cc}");
        }
        assert_eq!(banner_name("PC방 별빛"), "Byeolbit PC Bang");
        assert_eq!(banner_name("Netzwerk Café Kiel"), "Netzwerk Café Kiel");
        assert!(local_names("de").iter().chain(local_names("tr")).chain(local_names("pl")).all(|n| n.chars().all(|ch| (ch as u32) < 0x250 || "«»".contains(ch))));
        assert!(c.extra["looks"].to_string().contains(&who), "the patch names it");
    }
}
