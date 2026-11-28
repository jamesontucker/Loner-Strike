#!/usr/bin/env python3
# The role every member has (Spectators by default), so the Discord member list shows
# "Spectators" instead of a plain "Online". Discord has no default role, so the bot checks the
# member list every few minutes and gives it to whoever is missing it.
#
# Needs the bot's Server Members Intent (Developer Portal > Bot) to list members. The role is
# found by name (DISCORD_EVERYONE_ROLE, "" turns this off), so renaming it there means changing
# that setting too.
import time

import community as cm

EVERY_SECS = 120
PAUSE = 0.5          # between role adds (well inside Discord's rate limits)
PAGE = 1000          # members per list call (Discord's maximum)


class Everyone:
    def __init__(self, bot, guild, name="Spectators", log=None):
        self.bot, self.guild, self.name = bot, str(guild), name
        self.log = log or cm.log
        self.role = ""
        self.warned = set()

    def _warn(self, what):
        # each problem logged once, not every few minutes
        if what not in self.warned:
            self.warned.add(what)
            self.log(f"everyone role: {what}")

    def find_role(self):
        code, roles = self.bot.api("GET", f"/guilds/{self.guild}/roles")
        if code != 200 or not isinstance(roles, list):
            self._warn(f"couldn't read the roles (status {code})")
            return ""
        return next((str(r["id"]) for r in roles if r.get("name") == self.name), "")

    def members(self):
        after = "0"
        while True:
            code, page = self.bot.api("GET", f"/guilds/{self.guild}/members?limit={PAGE}&after={after}")
            if code != 200 or not isinstance(page, list):
                self._warn(f"couldn't list members (status {code}; is the Server Members Intent on?)")
                return
            yield from page
            if len(page) < PAGE:
                return
            after = str(page[-1]["user"]["id"])

    def update(self):
        """Gives the role to members missing it; the number given."""
        self.role = self.role or self.find_role()
        if not self.role:
            self._warn(f"no role named {self.name!r}")
            return 0
        given = 0
        for m in self.members():
            user = m.get("user") or {}
            if user.get("bot") or self.role in (m.get("roles") or []) or m.get("pending"):
                continue
            code, _ = self.bot.api("PUT", f"/guilds/{self.guild}/members/{user['id']}/roles/{self.role}",
                                   reason="everyone gets this role")
            if code == 204:
                given += 1
            elif code == 404:
                # the role was deleted or renamed: look it up again next time
                self.role = ""
                return given
            time.sleep(PAUSE)
        return given

    def run(self):
        while True:
            try:
                self.update()
            except Exception as e:  # one bad check never stops the loop
                self.log(f"everyone role: {e}")
            time.sleep(EVERY_SECS)
