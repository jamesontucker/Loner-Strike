// Account passwords, kept as "$1$<16 salt>$<64 hash>": SHA-256, salted, PW_ROUNDS times over.
// What a player types is 11 characters at most, so a typed or an older plain password is never one of these.

#define PW_SIZE 96
#define PW_TYPED 11
#define PW_ROUNDS 500

stock bool:pwIsHash(const stored[]){
	
	if(strlen(stored) != 84 || !equal(stored, "$1$", 3) || stored[19] != '$') return false;
	
	for(new i = 3; i < 84; i++){
		if(i == 19) continue;
		new c = stored[i];
		if(!('0' <= c <= '9' || 'a' <= c <= 'f' || 'A' <= c <= 'F')) return false;
	}
	return true;
}
stock bool:pwHash(const password[], const salt[], out[], length){
	
	new hash[65], text[128];
	
	for(new i = 0; i < PW_ROUNDS; i++){
		formatex(text, charsmax(text), "%s%s%s", hash, salt, password);
		hash_string(text, Hash_Sha256, hash, charsmax(hash));
		if(strlen(hash) != 64) return false;
	}
	formatex(out, length, "$1$%s$%s", salt, hash);
	return true;
}
// Is this the password of the account? One that isn't converted yet is compared as it is.
stock bool:pwCheck(const typed[], const stored[]){
	
	if(pwIsHash(stored)){
		new salt[17], hash[PW_SIZE];
		copy(salt, charsmax(salt), stored[3]);
		return pwHash(typed, salt, hash, charsmax(hash)) && equal(hash, stored);
	}
	new len = strlen(stored);
	return 1 < len <= PW_TYPED && equal(typed, stored);
}
// False if it couldn't be made: nothing is to be saved then
stock bool:pwMake(const password[], out[], length){
	
	new salt[65], text[128];
	formatex(text, charsmax(text), "%d %d %d %d %f", random_num(0, 2147483646), random_num(0, 2147483646), random_num(0, 2147483646), get_systime(), get_gametime());
	hash_string(text, Hash_Sha256, salt, charsmax(salt));
	salt[16] = 0;
	
	return pwHash(password, salt, out, length) && pwIsHash(out) && pwCheck(password, out);
}
// A saved password as the plugin uses it. True if it's a plain one from before, to convert.
stock bool:pwRead(const saved[], out[], length){
	
	copy(out, length, saved);
	// (one this version can't read stays as it is: nobody logs in with it, an admin can clear it)
	if(pwIsHash(saved) || (saved[0] == '$' && strlen(saved) > PW_TYPED)) return false;
	
	copy(out, min(length, PW_TYPED), saved);
	replace_all(out, length, " ", "");
	return strlen(out) > 1;
}
