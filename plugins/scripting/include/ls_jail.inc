// Jailbreak's spoken orders, as gm_botchat reads them and gm_jail carries them out (jb_spoken, jb_ask)
#if defined _ls_jail_included
	#endinput
#endif
#define _ls_jail_included

// the warden's orders to the prisoners
enum
{
	JO_NONE = 0, JO_OPEN, JO_FREEDAY, JO_STAY, JO_FOLLOW, JO_COME, JO_GOTO, JO_OUT, JO_CELLS, JO_LINEUP,
	JO_RACE, JO_BOX, JO_SIMON, JO_REDLIGHT, JO_REACT, JO_HIDE, JO_STOP, JO_CANCEL, JO_WARDAY, JO_HNSDAY,
	// what they do where they stand
	JO_CROUCH, JO_STAND, JO_JUMP, JO_SPIN, JO_DANCE, JO_AWAY, JO_LOOK, JO_UP, JO_DOWN, JO_DROP,
	// calls in a game, a countdown's end
	JO_RED, JO_GREEN, JO_GO, JO_KOS,
	// a guard's orders to the guard bots
	JG_COVER, JG_FOLLOW, JG_COME, JG_STAY, JG_HOLDFIRE, JG_KILL, JG_FREE,
	JO_KINDS
}

// where
enum { JP_AIM = 0, JP_ME, JP_CELLS, JP_POOL, JP_YARD, JP_ARMORY, JP_WALL }

// flags
#define JF_SIMON  1		// "Simon says" in front of it
#define JF_FIRST  2		// the first one wins (not: the last one's out)
#define JF_ARM    4		// on the warden's "go"
#define JF_CROUCH 8		// the last one to: crouch (else jump)
#define JF_LONG   16	// keep doing it
#define JF_WITH   32	// with the order before it in the same line
#define JF_TWO    64	// "you two": the ones he's looking at
#define JF_ONE    128	// "you there"
#define JF_THREE  256	// "you three"

// what someone asks the warden
enum { JW_NONE = 0, JW_ORDER, JW_REPEAT, JW_REBELS, JW_LEFT, JW_LR, JW_FREEDAY, JW_OPEN, JW_GAME, JW_STOP, JW_GUN, JW_MERCY, JW_COMMAND }
// its answer
enum { JR_NO = 0, JR_YES, JR_IS, JR_LATER }

// jb_state(what)
enum { JS_WARDEN = 0, JS_ORDER, JS_OPEN, JS_REBELS, JS_LEFT, JS_DUEL, JS_LIVE, JS_WARDENBOT }
