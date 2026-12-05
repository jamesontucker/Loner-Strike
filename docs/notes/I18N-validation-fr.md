# fr validation: what was applied

Inputs: two independent reviews of all French text, app, Studio node catalog and loner_fr.txt
(A: 145 findings, B: 156). 301 findings in all; about 40 keys were named by both A and B. Where
they were, the better wording won, and some pairs were merged.

- **Applied: 293** (A 140, B 153: as proposed, the better of A/B, merged, or with small wording
  changes so they fit the sweeps below).
- **Rejected as written: 8** (A 5, B 3, below). Each of those keys still got a fix.

Decisions made with the user before the pass: the Publish zip is « paquet » everywhere; the 3D
views read physical key positions, so movement hints say Z Q S D and A/E (AZERTY); no
typographic space inside markup, entities or code samples.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A play switch.pick | « Choisis la map où y jouer » | Still doubles the complement (où … y) | « Choisis la map sur laquelle jouer. » |
| A play switch.same | « Choisis la map où passer. » | Unclear | « Choisis la map à lancer. » |
| A getMore replacesOne/Few/More | « (sauvegardé avant) » | Still agrees with the file(s) | « Une sauvegarde est faite avant. » on every form |
| A panels crouchJumpSpots | « Passages accroupis et sauts » | Wrong sense (passages) | « Endroits où l'on s'accroupit ou saute » |
| B panels crouchJumpSpots | « Spots d'accroupi et de saut » | « accroupi » is not a noun | same as above |
| B community addCommunity, browseCommunity | « Ajouter à Communauté » (no article) | Reads ungrammatical in a button | A's « Ajouter à la Communauté » / « Parcourir la Communauté », quoted the same way in the 5 instructions |
| B moderation stateWord.removed | « Retirée » | The row follows « Modérateur » (a role state), not only a candidature | « Rôle retiré » |
| A studio/nodes up~perk_* « Pied léger » | Studio to « Pied léger » | B aligned the game to Studio's « Pieds légers » instead | « Pieds légers » in game (CP_PK_LIGHT_FEET), Studio and glossary |

## Picks between A and B (and small changes)

- players makeAdminAsk: B's « slayer » (A: « slay les joueurs »).
- rules notes.gm_welcome: B's « Affiché à ton arrivée ou à celle d'un ami » (A's « toi ou un ami
  arrivez » is awkward agreement).
- game GM_MAPS_PRESETS: A's « choisissent leur mode » (B's « mode auto » loses the meaning).
- game LST_HUD_DOWN: B's « pour te relever » would mean getting up alone; « %d s pour qu'on te
  relève ».
- game RC_PLACE: `%de` gave « 1e » for the winner and the plugin can't special-case 1, so
  RC_PLACE = `%d` with « termine en position %s » / « Arrivée : position %s ».
- moderation modTab.adminsAndModeratorsInThe: entity fix applied, tail kept « jusqu'à levée »
  (consistent with misc mute.time.0 and server community.aMuteCanLastA).
- community botSupport: B's « Prise en charge des bots »; misc playVoice: A's « ouvre aussi ton
  micro »; moderation reservedSlots: B's « kické »; servers security.*.why: B's « Réduis… » with
  A's « passe à une offre… ».
- Studio (helper): hostage~stop A, game~time B, timer~clear « Arrêter le timer » (not Annuler),
  free_spot « Chercher une place libre près de ».

## Patterns swept across all of fr (app, nodes.json, loner_fr.txt)

- Markup and code: the broken `&gt ;` (U+00A0) in moderation and the ls_shop `;` example fixed; a
  scan of every entity, `<code>`/`<span>` sample and backtick span found no other space inside.
- AZERTY: about 20 extra movement hints in editor, navfix and toolsCommon now say Z Q S D, A/E;
  Hammer mouse-look key « W ».
- « package » → « paquet »: 18 strings in community.json (glossary row added).
- Busy labels follow their button: « Suppression… » → « Retrait… » next to Retirer in admins,
  assets, bots, community, getMore, misc, mods, players, settings, sounds; editor
  leakTools.forgetting → « Oubli en cours… ».
- Colon form for names and durations in toasts: server (8), getMore, sounds (4), backup, doctor,
  misc job.soFar, health aboutLeft/botsRecorded, callouts picked, studio/editor (6);
  « la version du {{whenText}} » → parentheses (3 + dates).
- Gender for the user: GM_SPECTATING, EX_KICK_*, CP_LOBBY_SAY_SQUAD, playercfg spectator line,
  « Toi seul », « tu es connecté », sharing info lines.
- Bare « rejoindre »: 8 more strings now say « en arrivant sur le serveur » or have an object.
- « Internet » → « internet » in prose (8 strings; Windows' « Réseau et Internet » and the
  Internet tab kept).
- Calques: « Le garder sûr », « propres à Loner-Strike », « Recul » (ZE knockback), « Montant »
  for non-money amounts (14 nodes → « Quantité »), « panoramique » (8 → « déplacer la vue »),
  « Zone sûre » (4 nodes + CP_SAFE_ZONE_M → « zone de sécurité »), « Suivante dans la liste » →
  « Suivant », « Continuer » → « Continuer de tourner après la fermeture » (5 strings).
- Typography: thousands separator U+00A0 in prose (sounds, server, 3 nodes), « … » for "..."
  (about 45 nodes), space before % in the game file (7 lines).
