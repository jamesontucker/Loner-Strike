/* MOTD windows for every client: some clients draw a MOTD as plain text only, so their players
 * get the page as text instead.
 *
 * Such a client is told by a cvar it has and Valve's game doesn't (host_ver: Valve's answers
 * "Bad CVAR request"), asked as the player comes in (the welcome page waits 2 seconds).
 *
 * Use: ls_motd_putinserver(id) in client_putinserver, ls_motd_disconnected(id) in
 * client_disconnected, ls_show_motd(id, html, title) where show_motd was. A page asked for before
 * the client answered waits for the answer (a late one too), at most LS_MOTD_WAIT seconds. */

#if defined _ls_motd_included
	#endinput
#endif
#define _ls_motd_included

/* (sends the page itself: show_motd would open a short one as a file, ls_motd_send.inc) */
#include <ls_motd_send>

/* 0: not known yet, 1: draws text only, -1: draws HTML */
stock g_LsMotdPlain[MAX_PLAYERS + 1]
/* A page asked for before the answer came: shown once it does (or as HTML after LS_MOTD_WAIT) */
#define LS_MOTD_WAIT 3.0
#define LS_MOTD_TASK 917400
stock g_LsMotdPending[MAX_PLAYERS + 1][1536]
stock g_LsMotdPendingTitle[MAX_PLAYERS + 1][64]

stock ls_motd_putinserver(id)
{
	g_LsMotdPlain[id] = 0
	g_LsMotdPending[id][0] = 0
	if (!is_user_bot(id) && !is_user_hltv(id))
		query_client_cvar(id, "host_ver", "ls_motd_host_ver")
}

stock ls_motd_disconnected(id)
{
	g_LsMotdPlain[id] = 0
	g_LsMotdPending[id][0] = 0
	remove_task(LS_MOTD_TASK + id)
}

/* (may come after the page was asked for: it's shown now, in the form this client draws) */
public ls_motd_host_ver(id, const cvar[], const value[])
{
	if (!is_user_connected(id))
		return
	g_LsMotdPlain[id] = (value[0] && !equali(value, "Bad CVAR request")) ? 1 : -1
	ls_motd_flush(id)
}

public ls_motd_wait_over(taskid)
{
	new id = taskid - LS_MOTD_TASK
	if (!is_user_connected(id))
		return
	/* no answer at all: Valve's game always answers, so as HTML */
	if (g_LsMotdPlain[id] == 0)
		g_LsMotdPlain[id] = -1
	ls_motd_flush(id)
}

stock ls_motd_flush(id)
{
	remove_task(LS_MOTD_TASK + id)
	if (!g_LsMotdPending[id][0])
		return
	ls_show_motd(id, g_LsMotdPending[id], g_LsMotdPendingTitle[id])
	g_LsMotdPending[id][0] = 0
}

stock bool:ls_motd_plain(id)
{
	return g_LsMotdPlain[id] == 1
}

/* one HTML entity at html[i] ("&amp;"): its character in out[n], how many bytes it took (0: not one) */
stock ls_motd_entity(const html[], i, &c)
{
	static const ENT[][] = { "&amp;", "&lt;", "&gt;", "&quot;", "&#39;", "&nbsp;", "&apos;" }
	static const CH[] = { '&', '<', '>', '"', 39, ' ', 39 }
	for (new e = 0; e < sizeof ENT; e++)
	{
		new l = strlen(ENT[e])
		if (equali(html[i], ENT[e], l))
		{
			c = CH[e]
			return l
		}
	}
	return 0
}

/* The text of an HTML page: no head, style or script; a paragraph break for <p>, <div>, <h1>-<h6>
 * and <table>, a line break for <br>, <tr> and <li> ("- " before an item); two spaces between
 * table cells; entities as characters; runs of spaces and the source's own line breaks as one
 * space (inside <pre> as they are); never more than one blank line. */
stock ls_html_to_text(const html[], out[], len)
{
	new n, i, c, bool:skip, bool:space, bool:gap, bool:pre, nl = 2
	static tag[16]
	while (html[i] && n < len - 3)
	{
		c = html[i]
		if (c == '<')
		{
			new t = 0, j = i + 1
			new bool:closing = html[j] == '/'
			if (closing)
				j++
			while (html[j] && html[j] != '>' && html[j] != ' ' && t < charsmax(tag))
				tag[t++] = tolower(html[j++])
			tag[t] = 0
			while (html[j] && html[j] != '>')
				j++
			i = html[j] ? j + 1 : j
			if (equal(tag, "head") || equal(tag, "style") || equal(tag, "script"))
			{
				skip = !closing
				continue
			}
			if (skip)
				continue
			if (equal(tag, "pre"))
				pre = !closing
			// how many line breaks this tag wants before what follows: 2 a paragraph, 1 a line
			new want = 0
			if (equal(tag, "p") || equal(tag, "div") || equal(tag, "table") || (tag[0] == 'h' && tag[1] >= '1' && tag[1] <= '6' && !tag[2]))
				want = 2
			else if (equal(tag, "br") || equal(tag, "tr") || equal(tag, "li") || equal(tag, "ul") || equal(tag, "ol"))
				want = 1
			if (want)
			{
				while (nl < want && n < len - 3)
				{
					out[n++] = '^n'
					nl++
				}
				space = gap = false
				if (equal(tag, "li") && !closing)
				{
					out[n++] = '-'
					out[n++] = ' '
					nl = 0
				}
			}
			else if (equal(tag, "td") && closing && nl == 0)
				gap = true
			continue
		}
		if (skip)
		{
			i++
			continue
		}
		if (c == '&')
		{
			new ch, l = ls_motd_entity(html, i, ch)
			i += l ? l : 1
			if (l)
				c = ch
		}
		else
			i++
		// (<pre>: as it is, its line breaks and spaces kept)
		if (pre)
		{
			if (c == '^r')
				continue
			out[n++] = c
			nl = c == '^n' ? nl + 1 : 0
			space = gap = false
			continue
		}
		if (c == ' ' || c == '^t' || c == '^n' || c == '^r')
		{
			space = nl == 0
			continue
		}
		if (gap && n < len - 4)
		{
			out[n++] = ' '
			out[n++] = ' '
		}
		else if (space)
			out[n++] = ' '
		space = gap = false
		out[n++] = c
		nl = 0
	}
	// cut short: never in the middle of a UTF-8 letter (a broken one draws as junk)
	if (html[i])
		n = ls_utf8_whole(out, n)
	// (no line break at the end)
	while (n > 0 && (out[n - 1] == '^n' || out[n - 1] == ' '))
		n--
	out[n] = 0
	return n
}

/* How many of the first n bytes of text end on a whole UTF-8 letter */
stock ls_utf8_whole(const text[], n)
{
	if (n <= 0)
		return 0
	new k = n - 1
	while (k > 0 && (text[k] & 0xC0) == 0x80 && n - k < 4)
		k--
	new c = text[k] & 0xFF
	if (c < 0xC0)
		return (c & 0xC0) == 0x80 ? k : n
	new want = c >= 0xF0 ? 4 : (c >= 0xE0 ? 3 : 2)
	return n - k < want ? k : n
}

/* show_motd (ls_motd_send), as text for a client that can't draw HTML. Before the client's answer (just after
 * it came in) the page waits for it, up to LS_MOTD_WAIT seconds. */
stock ls_show_motd(id, const html[], const title[])
{
	if (g_LsMotdPlain[id] == 0 && is_user_connected(id) && !is_user_bot(id))
	{
		copy(g_LsMotdPending[id], charsmax(g_LsMotdPending[]), html)
		copy(g_LsMotdPendingTitle[id], charsmax(g_LsMotdPendingTitle[]), title)
		remove_task(LS_MOTD_TASK + id)
		set_task(LS_MOTD_WAIT, "ls_motd_wait_over", LS_MOTD_TASK + id)
		return
	}
	if (!ls_motd_plain(id))
	{
		ls_motd_send(id, html, title)
		return
	}
	static text[1536]
	ls_html_to_text(html, text, charsmax(text))
	ls_motd_send(id, text, title)
}
