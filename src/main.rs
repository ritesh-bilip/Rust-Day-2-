fn main() {
    // println!("Hello, world!");
    let outside_var:u8 = 10;
    {
        let inside_var:u8 = 20;
        println!("Inside block: outside_var = {}, inside_var = {}", outside_var, inside_var);
        // You can access outside_var here
    }
    println!("Outside block: outside_var = {}", outside_var);
    // You cannot access inside_var here, it is out of scope
    let a=5;
    let b=a;
    println!("a = {}, b = {}", a, b);

    let str1=String::from("Hello");//str1 is the owner of the string "Hello"
    let str2=str1;//transfer of ownership.make str2 is the new owner
    // println!("str1` = {}", str1);
    //this will cause an error because str1 is no longer valid after the ownership transfer
    println!("str2 = {}", str2);//this will print "Hello" because str2 is the new owner of the string
    let x:u8=5;
    process_integer(x);//passing x to the function process_integer
    println!("After function call: x = {}", x);//x is still valid here because it was passed by value to the function\
    let s=String::from("Hello");//s is the owner of the string "Hello"
    process_string(s);//passing s to the function process_string
    // println!("After function call: s = {}", s);
    //this will cause an error because s is no longer valid after the ownership transfer to the function process_string


}
fn process_integer(x:u8){
    println!("Processing integer: {}", x);
}
fn process_string(item:String){
    println!("Processing string: {}", item);
    //item is dropped here, and the memory is freed
}
//its  like gobal variable and local variable in function , the outside_var is accessible in the inner block, but the inside_var is not accessible outside of its block.
