fn main() {
    println!("Declaring");
    let x: i32 = 32;
    println!("x = {}", x);

    let y: bool = true;
    println!("y = {}", y);

    println!("\nMutating z");
    let mut z: u8 = 255;
    println!("z = {}", z);

    z = 64;
    println!("z is now {}", z);

    println!("\nShadowing z");
    let z: bool = true;
    println!("z is now {}", z);

    println!("\nCreating a string constant");
    const LANG: &str = "Rust";
    println!("LANG = {}", LANG);
}
