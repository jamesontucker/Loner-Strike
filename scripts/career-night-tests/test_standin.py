#!/usr/bin/env python3
"""python3 scripts/career-night-tests/test_standin.py: the stand-in reads its --cmds file as bytes, so a line in any
language is typed whole (a Russian all-chat line with "х" was cut at its 0x85 byte, 2026-12-16)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from standin import cmd_lines, shown  # noqa: E402


class CmdLines(unittest.TestCase):
    def test_a_russian_line_is_whole(self):
        line = 'say "пацаны, как дела у вас? хорошо всё? Рома тут"'
        lines, rest = cmd_lines((line + '\n').encode())
        self.assertEqual(rest, b'')
        self.assertEqual(len(lines), 1)
        self.assertEqual(lines[0].encode('latin-1'), line.encode())
        self.assertEqual(shown(lines[0]), line)
        # (the old reading: latin-1 then str.splitlines() made two lines of it, the first ending in half a letter)
        self.assertEqual(len((line + '\n').encode().decode('latin-1').splitlines()), 2)

    def test_every_script_and_line_ends(self):
        text = 'say "ахах повезло"\r\nsay_team "你好 兄弟"\n  say "ナイス ㅋㅋ"  \n\nquit\n'
        lines, rest = cmd_lines(text.encode())
        self.assertEqual([shown(x) for x in lines], ['say "ахах повезло"', 'say_team "你好 兄弟"', 'say "ナイス ㅋㅋ"', 'quit'])
        self.assertEqual(rest, b'')

    def test_an_unfinished_line_waits(self):
        data = 'say "раз два"\nsay "хо'.encode()
        lines, rest = cmd_lines(data)
        self.assertEqual([shown(x) for x in lines], ['say "раз два"'])
        more, rest = cmd_lines(rest + 'рошо"\n'.encode())
        self.assertEqual([shown(x) for x in more], ['say "хорошо"'])
        self.assertEqual(rest, b'')


if __name__ == '__main__':
    unittest.main()
