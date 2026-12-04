fn main () {
    // Declare variables with different data types

    let age: i32 = 14;
    let population: u64 = 7_900_000_000;
    let height: f64 = 1.72;
    let temperature: f32 = 36.6;
    let grade: char = 'A';
    let is_student: bool = true;
    
    // Print variable values
    println!("Age: {}", age);
    println!("Population: {}", population);
    println!("Height: {}", height);
    println!("Temperature: {}", temperature);
    println!("Grade: {}", grade);
    println!("Is student: {}", is_student);

    // Print memory sizes

    println!("\nMemory Sizes:");
    println!("Age: {} bytes", std::mem::size_of_val(&age));
    println!("Population: {} bytes", std::mem::size_of_val(&population));
    println!("Height: {} bytes", std::mem::size_of_val(&height));
    println!("Temperature: {} bytes", std::mem::size_of_val(&temperature));
    println!("Grade: {} bytes", std::mem::size_of_val(&grade));
    println!("Is student: {} bytes", std::mem::size_of_val(&is_student));
}
