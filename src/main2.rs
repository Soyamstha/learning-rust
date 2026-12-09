fn main() {
    println!("Welcome to Rust Lesson 2!");

    greet();

    println!("let print sum of number using function sending number as a parameter");
    let a = 10;
    let b = 20;
    sum(a,b);
    println!("let print sub of number using function sending number as a parameter and return it to main function");
    let s = sub(a,b);
    println!("The difference of {} and {} is {}",a,b,s);
    println!("let print even or odd using function sending number as a parameter");
    even_odd(a);
}

fn greet() {
    println!("Hello, welcome to Rust backend development!");
    println!("We will learn about functions in this lesson");
}
fn sum(c:i32,d:i32)
{
    println!("The sum of {} and {} is {}",c,d,c+d);
}
fn sub(c:i32,d:i32)->i32
{
    return c-d;
}
fn even_odd(c:i32)
{
    if c%2==0
    {
        println!("{} is even",c);
    }
    else
    {
        println!("{} is odd",c);
    }
}