fn main() {
    let exa = String::from("Hello");
    reverse_str(&exa);
    let mut arr = [1];
}

fn reverse_str(input:&str) {

    let inp:String = input.chars().rev().collect();
    
    // let mut ans: std::iter::Rev<std::slice::Iter<'_, u8>> = bytes.iter().rev() as u8;


    println!("{}" , inp);

    // for (index , &item) in bytes.iter().enumerate() {
    //     let mut each_char = item as char;
    //     ans += each_char;
    //     println!("{:?}" , each_char);
    //     // let mut reversed:char = item.parse().expect("Failed to parse");
    //     // println!("{}" , reversed)
    //     // reversed.push_str(b'item')
    // }


}
