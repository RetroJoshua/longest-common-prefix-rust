//use std::fmt::Display;
fn longest_common_prefix(strs: Vec<String>)->String{
	if strs.is_empty(){
		return String::new();
	}
	
	//Start with the first string as the initial prefix
	let mut prefix = strs[0].clone();
	
	//Compare with each subsequent string
	for s in strs.iter().skip(1){
		//Find the common prefix between current prefix and string s
		let mut common_len = 0;
		let prefix_chars: Vec<char> = prefix.chars().collect();
		let s_chars: Vec<char> = s.chars().collect();
		
		for i in 0..std::cmp::min(prefix_chars.len(), s_chars.len()) {
			if prefix_chars[i] == s_chars[i]{
				common_len += 1;
			}else{
				break;
			}
		}
		
		// Update prefix to the common part
		prefix = prefix_chars[..common_len].iter().collect();
		
		//If prefix becomes empty, no need to continue
		if prefix.is_empty(){
			break;
		}
	}
	prefix
}
fn main() {
    println!("Hello, world!");
    let strs1 = vec![
		"flower".to_string(),
		"flow".to_string(),
		"flight".to_string()
		];
		
	println!("Input: {:?}",strs1);
	println!("Output: \"{}\"", longest_common_prefix(strs1));
	
	//Example 2
	
	let strs2 = vec![
		"dog".to_string(),
		"racecar".to_string(),
		"car".to_string()
		];
	println!("Input: {:?}",strs2);
	println!("Output: \"{}\"", longest_common_prefix(strs2));
	
	
	//Edge case: empty array
	let strs3: Vec<String>  = vec![];
	println!("Input: {:?}",strs3);
	println!("Output: \"{}\"", longest_common_prefix(strs3));
}
	
