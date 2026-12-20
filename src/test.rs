fn main(){
  let s:String=get_string();// trasfer of ownership, s is the new owner of the string "Hello"
  println!("s = {}", s);
  let s2:String=String::from("world");// s2 is the owner of the string "world"
  let s3:String=send_get_string(s2);//transfer of ownership, s3 is the new owner of the string "world"
  println!("s3 = {}", s3);
}
fn get_string()->String{
  let new_string:String=String::from("Hello");//owner of the string "Hello"
  return new_string;
}
fn send_get_string(recivend_string:String)->String{
  return recivend_string;
}