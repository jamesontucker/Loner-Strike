#!/usr/bin/env python3
"""python3 scripts/career-night-tests/test_standin.py: the stand-in reads its --cmds file as bytes, so a line in any
language is typed whole (a Russian all-chat line with "х" was cut at its 0x85 byte, 2026-12-16)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import standin  # noqa: E402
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


class Hear(unittest.TestCase):
    def test_a_plugin_print_is_heard_once(self):
        c = standin.Client.__new__(standin.Client)
        c.hear_words, c.heard = ['Running '], {}
        got = []
        old, standin.say = standin.say, lambda *a: got.append(' '.join(str(x) for x in a))
        try:
            # (TextMsg: the message id, its length, print_chat 3, the text, a 0; a SayText chat line beside it)
            body = b'\x4a\x16\x03Running Long A split.\x00\x4b\x20\x01\x02Tester : lets do long a split\x00'
            c.hear(body)
            c.hear(body)
        finally:
            standin.say = old
        self.assertEqual(got, ['heard: Running Long A split.'])

    def test_a_colored_line_is_one_text(self):
        c = standin.Client.__new__(standin.Client)
        c.hear_words, c.heard = ['Heard:'], {}
        got = []
        old, standin.say = standin.say, lambda *a: got.append(' '.join(str(x) for x in a))
        try:
            c.hear(b'\x4c\x1a\x02\x04Heard:\x01 "suggest long a"\x00')
        finally:
            standin.say = old
        self.assertEqual(got, ['heard: Heard: "suggest long a"'])

    def test_a_players_team_chat_shows_with_the_name(self):
        # (SayText from a bot's say_team: the sender, "#Cstrike_Chat_CT", the name and the words as their own strings)
        c = standin.Client.__new__(standin.Client)
        c.hear_words, c.heard = [') ok ', ') nah not this round'], {}
        got = []
        old, standin.say = standin.say, lambda *a: got.append(' '.join(str(x) for x in a))
        try:
            c.hear(b'\x4b\x2c\x03\x02#Cstrike_Chat_CT\x00[aSc]Mara\x00ok Rival pistol cat stack\x00')
            c.hear(b'\x4b\x2c\x03\x02#Cstrike_Chat_CT_Dead\x00[aSc]Mara\x00nah not this round\x00')
            # (as the game sends it: the name string empty, the sender's slot named in its userinfo before)
            c.hear(b'\x0d\x04\x07\x00\x00\x00\\bottomcolor\\6\\name\\[aSc]Mara\\model\\gign\x00' + bytes(16))
            c.hear(b'\x4b\x24\x05#Cstrike_Chat_CT\x00\x00ok SK save B stack\x00')
        finally:
            standin.say = old
        self.assertEqual(got, ['heard: ([aSc]Mara) ok Rival pistol cat stack', 'heard: ([aSc]Mara) nah not this round', 'heard: ([aSc]Mara) ok SK save B stack'])


if __name__ == '__main__':
    unittest.main()
