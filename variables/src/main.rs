// Variables and Mutability

fn main() {
    // Variables are immutable by default.
    let mut x = 5; // adding mut makes our variable mutable.
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    // * Declaring Constants
    // Always annotate and must be constant declaration.
    const HOUR_IN_SECONDS: u32 = 60 * 60; 
    println!("Constant value is: {HOUR_IN_SECONDS}");
    //Not allowed to use mut with constants.

    // * Shadowing
    // We can shadow a variable by using the same variable's name adn repeating the use of the let keyword.
    
    let y = 5; // first binds y to a value of 5.
    let y = y + 1; // New variable is created by repeating let y =, taking the original value and adding 1
    
    {
        let y = y * 2; // Here let statement also shadows y and creates a new variable.
        // Multiplying the previous value by 2 to give y a value of 12.
        println!("The value of y in the inner scope is: {y}");
    } 
    // Inner shadowing ends here and y return to begin 6.

    println!("The value of y is: {y}");

    // We are effectively crating a new variable when we use the let keyword again, we can change the type of the value but reuse the same name.
    // example:
    let spaces = "   "; // This one is string type
    println!("Variable spaces stores: {spaces}");

    let spaces = spaces.len(); // This one is number type.
    println!("Variable spaces stores: {spaces}");

    // let mut spaces = "   ";
    // spaces = spaces.len(); // ! We will get compile-time error.(we're not allowed to mutate a variables's type)

}