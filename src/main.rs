fn main() {
    let name = String::from("test");
    let mut age: i32 = 25;
    let email = "test@example.com";
    let is_active = true;

    age = 26;

    println!("===== USER PROFILE =====");
    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Email: {}", email);
    println!("Active: {}", is_active);
}