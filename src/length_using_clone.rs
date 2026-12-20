fn main(){
  let s1:String=String::from("Hello");//s1 is the owner of the string "Hello"
  let len=claculate_length(s1.clone());// pass the clone of s1 to the function claculate_length, so that s1 is still valid after the function call
  print!("the length of {} is {}",s1,len);
}
fn claculate_length(s:String)->usize{
  return s.len();
}