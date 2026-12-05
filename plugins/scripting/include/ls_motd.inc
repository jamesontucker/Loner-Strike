/* MOTD windows for every client: Xash3D's GoldSrc mode (cs16-client) draws a MOTD as plain text
 * ("we still don't support html tags in motd"), so its players get the page as text instead.
 *
 * A Xash3D client is told by the cvar it has and Valve's game doesn't (host_ver: Valve's answers
 * "Bad CVAR request"), asked as the player comes in, and by the "[Xash3D]" it puts before names by
 * default, which counts at once (before the answer is back).
 *
 * Use: ls_motd_putinserver(id) in client_putinserver, ls_motd_disconnected(id) in
 * client_disconnected, ls_show_motd(id, html, title) where show_motd was. */

#if defined _ls_motd_included
	#endinput
#endif
#define _ls_motd_included

/* 0: not known yet, 1: draws text only (Xash3D), -1: draws HTML */
stock g_LsMotdPlain[MAX_PLAYERS + 1]

stock ls_motd_putinserver(id)
{
	g_LsMotdPlain[id] = 0
	if (!is_user_bot(id) && !is_user_hltv(id))
		query_client_cvar(id, "host_ver", "ls_motd_host_ver")
}

stock ls_motd_disconnected(id)
{
	g_LsMotdPlain[id] = 0
}

public ls_motd_host_ver(id, const cvar[], const value[])
{
	if (!is_user_connected(id))
		return
	g_LsMotdPlain[id] = (value[0] && !equali(value, "Bad CVAR request")) ? 1 : -1
}

stock bool:ls_motd_plain(id)
{
	if (g_LsMotdPlain[id] == 1)
		return true
	new name[16]
	get_user_name(id, name, charsmax(name))
	return equali(name, "[Xash3D]", 8) != 0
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
	// (no line break at the end)
	while (n > 0 && (out[n - 1] == '^n' || out[n - 1] == ' '))
		n--
	out[n] = 0
	return n
}

/* show_motd, as text for a client that can't draw HTML */
stock ls_show_motd(id, const html[], const title[])
{
	if (!ls_motd_plain(id))
	{
		show_motd(id, html, title)
		return
	}
	static text[1536]
	ls_html_to_text(html, text, charsmax(text))
	show_motd(id, text, title)
}
