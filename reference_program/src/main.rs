fn main() {
    let mut x=5;
    x=x+1;//6
    let y=&mut x;
    *y+=1;// * is the dereferencing operator, so this line is equivalent to x+=1, now x=7
    println!("Adress of y is: {:p}", y);
    println!("The value of y is: {}", y);//auto dereferencing
    // Danling references
    let reference_to_nothing=create_string_ref();
}
fn create_string_ref() -> &String {
    let s=String::from("hello");
    return &s;
}