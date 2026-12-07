#include <	amxmodx		>
#include <	amxmisc		>
#include <	cstrike		>
#include <	fun		>
#include <	fakemeta	>
#include <	fakemeta_util	>
#include <	engine		>
#include <	csx		>
#include <	fvault		>
#include <	http2		>
#include <	xs		>

public data(id){
	
	new month;
	date(_,month,_);
	
	if(userLastDay[id] != month){
		new ran = random(100) * ( userLevel[id] == 0 ? userLevel[id]+1 :userLevel[id] + 1 ) * 2;
		userNugget[id] += ran;
		chatPrint(id, PREFIX_LINE, "You got %s free nuggets", formatNumber(ran));
		userLastDay[id] = month;
	
	} else chatPrint(id, PREFIX_LINE, "You've already taken your free nuggets!");	
	
	chatPrint(id, PREFIX_NONE, "^3The next reward is next month");	
	
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
