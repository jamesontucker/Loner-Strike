// Loner-Strike: what the Deathrace plugins took from colorchat.inc, on AMX Mod X 1.10's own
// client_print_color (colorchat.inc isn't part of AMX Mod X 1.10)
#if defined _deathrace_compat_included
	#endinput
#endif
#define _deathrace_compat_included

enum Color
{
	NORMAL = 1,
	GREEN,
	TEAM_COLOR,
	GREY,
	RED,
	BLUE
}

stock ColorChat(id, Color:type, const msg[], any:...)
{
	new text[191];
	vformat(text, charsmax(text), msg, 4);
	new sender = print_team_default;
	switch (type)
	{
		case GREY: sender = print_team_grey;
		case RED: sender = print_team_red;
		case BLUE: sender = print_team_blue;
	}
	client_print_color(id, sender, "%s", text);
}
