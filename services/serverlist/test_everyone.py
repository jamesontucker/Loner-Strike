import unittest

import everyone


class FakeBot:
    def __init__(self, members, roles=None):
        self.members, self.calls = members, []
        self.roles = roles if roles is not None else [{"id": "9", "name": "Spectators"}]

    def api(self, method, path, body=None, reason=None):
        self.calls.append((method, path))
        if path.endswith("/roles") and method == "GET":
            return 200, self.roles
        if "/members?" in path:
            after = int(path.split("after=")[1])
            return 200, [m for m in self.members if int(m["user"]["id"]) > after][:everyone.PAGE]
        if method == "PUT":
            return 204, {}
        return 404, {}


class TestEveryone(unittest.TestCase):
    def setUp(self):
        everyone.PAUSE = 0

    def test_gives_only_to_people_missing_it(self):
        bot = FakeBot([
            {"user": {"id": "1"}, "roles": []},
            {"user": {"id": "2"}, "roles": ["9"]},
            {"user": {"id": "3", "bot": True}, "roles": []},
            {"user": {"id": "4"}, "roles": [], "pending": True},
        ])
        e = everyone.Everyone(bot, "100", log=lambda *_: None)
        self.assertEqual(e.update(), 1)
        self.assertIn(("PUT", "/guilds/100/members/1/roles/9"), bot.calls)

    def test_pages_through_members(self):
        everyone.PAGE, old = 2, everyone.PAGE
        try:
            bot = FakeBot([{"user": {"id": str(i)}, "roles": []} for i in range(1, 6)])
            self.assertEqual(everyone.Everyone(bot, "100", log=lambda *_: None).update(), 5)
        finally:
            everyone.PAGE = old

    def test_no_role_no_changes_and_one_warning(self):
        logs = []
        bot = FakeBot([{"user": {"id": "1"}, "roles": []}], roles=[])
        e = everyone.Everyone(bot, "100", log=logs.append)
        e.update(); e.update()
        self.assertFalse([c for c in bot.calls if c[0] == "PUT"])
        self.assertEqual(len(logs), 1)


if __name__ == "__main__":
    unittest.main()
