fn main(){
  let mut s1:String=String::from("Hello");//s1 is the owner of the string "Hello"
  let len=claculate_length(&s1);
  println!("the length of {} is {}",s1,len);
  append_string(&mut s1);
  println!("After appending: {}",s1);
}
fn claculate_length(s:&String)->usize{//pass the reference of s1 to the function claculate_length, so that s1 is still valid after the function call
  return s.len();
}
fn append_string(s2:&mut String){//pass the mutable reference of s to the function append_string, so that s is still valid after the function call
  s2.push_str(" world");
}