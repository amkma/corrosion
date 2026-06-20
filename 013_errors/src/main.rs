fn main() {
    /* panic! :
    simplest form of error handling.
    print error message, unwind the stack and exit the program.
    in case of multithreaded program, it exits the thread in which
    the panic! occured not the whole program. */
    fn drink(beverage: &str) {
        println!("drinking {}...", beverage);
        if beverage == "orange" {
            panic!()
        }
        println!("drank {}", beverage);
    }

    drink("vinegar");
    // drink("orange"); /* errors us out */
    /* to get a more detailed error run with Environmental variable:
    RUST_BACKTRACE = 1 with cargo run */

    /* panic by default unwinds before exiting meaning it unstacks all the
    way out and while unstacking it cleans the data of each stack it encounters
    if you want to make the resulting binary as small as possible go to
    cargo.toml and add the following lines:
    [profile.release]
    panic = 'abort'
    that will make it the responsibility of the operating system not the rust
    compiler. */

    /* Result:
    enum that represents the outcome of operation that would potentially fail.
    Ok(T) or Err(e).
    the result can be matched using match pattern */
    fn divide(
        x: f32,
        y: f32,
    ) -> Result<
        f32,          /* the desired result type */
        &'static str, /*the type of the potential error */
    > {
        if y == 0.0_f32 {
            return Err("No, can't divide be 0, no no no no");
        }
        Ok(x / y)
    }
    let result0 = divide(7.0, 0.0);

    /* Unwrapping */
    match result0 {
        Ok(n) => println!("result0 = {}", n),
        Err(e) => println!("{}", e),
    }

    println!("result0 = {:?}", result0);

    /* .unwrap() panics if error is returned.
    ? is like unwrap but instead of panic it returns an error. */
    /* the `?` operator can only be used in a function that returns `Result` or
    `Option` (or another type that implements `FromResidual`) */

    use std::{fs::File, io::Read, num::ParseIntError};
    fn numbers0() -> Result<(), ParseIntError> {
        let num0 = "10".parse::<u16>()?;
        println!("num0 processed successfully");
        let num1 = "a0".parse::<u16>()?;
        /* here it will stop executing the function and return the error  */
        println!("num1 processed successfully");

        Ok(())
    }

    println!("numbers0() = {:?}", numbers0());

    /* Type Alias.
    give an existing type an alias. */
    type U32 = i128; /* different from associated types in traits. */
    let num2: U32 = 16;
    fn readfile0(filename: &str) -> Result<String, std::io::Error> {
        let f = File::open(filename);
        let mut f = match f {
            /* if Ok, continue. */
            Ok(file) => file,
            /* if error exit the function and return the error wrapped. */
            Err(e) => return Err(e),
        };

        let mut s: String = String::new();
        match f.read_to_string(&mut s) {
            Ok(_) => Ok(s),
            Err(e) => Err(e),
        }
    }

    fn readfile1(filename: &str) -> Result<String, std::io::Error> {
        /* the ? method */
        let mut s: String = String::new();

        File::open(filename)?.read_to_string(&mut s)?;

        Ok(s)
    }

    let sf0 = readfile0("Cargo.lock").unwrap();
    let sf1 = readfile1("Cargo.lock").unwrap();

    println!("sf0 = {}", sf0);
    println!("sf1 = {}", sf1);

    /* map and and_then able us to process the values
    map returns it Result type still but.
    and_then you have to explicitly specify Result type. */
    fn add_too(n_str: &str) -> Result<i32, ParseIntError> {
        n_str.parse::<i32>().map(|i| i + 2)
    }

    fn add_two(n_str: &str) -> Result<i32, ParseIntError> {
        n_str.parse::<i32>().and_then(|i| Ok(i + 2))
    }
    println!("add_too(\"65\") = {:?}", add_too("65"));
    println!("add_two(\"65\") = {:?}", add_two("65"));


    /* a heavy example */
    /* Edit add alias */
    type Res<i32> = Result<i32,ParseIntError>;/* aliasing, both are the same */

    fn multiply(n1_str:&str,n2_str:&str) -> Res<i32>{
        n1_str.parse::<i32>()/* parse */
            .and_then(|n1| /* after recieving the value */
                 n2_str.parse::<i32>()/* parse the other */
            .map(|n2| n1*n2))/* then recieve the second value and multiply */
    }

    println!("multiply(\"15\",\"29\") = {:?}",multiply("15","29"));

    /* https://crates.io is the repository of rust packages.
    you can find and download packages from it.
    Packages in Rust are called Crates. */
    /* 2 Type of crates:
    Binary: Compiled into executable. A program you can run directly. 
    Library: compiled into a library.
    Reusable code that can be shared across multiple projects.
    
    Crate root: the root module for a crate
    for binary  : src/main.rs
    for library : src/lib.rs
    
    Modules: Grouped related items together.
    can be imported using namespace, avoiding naming collisions.
    controls privacy of its items.
    when comiling the compiler checks for crate root,
    then checks if modules are declared and look for submodules.
    
    Submodules: 
    could be written directly inline within curly braces,
    or in a file which has the module name ending in .rs,
    or a sole dirctory that has the name of the module and mod.rs inside of it.

    after installing rust.
    make an empty directory -> cmd it "cargo init" or "cargo new <cargo-name>"
    to make a library layout -> "cargo new <cargo-name> --lib".

    if not explicitly defined, crate name is the package name.

    One package can have at most one library crate but infinite binary crate.

    Modules orgainze code within crates into groups for readability and ease of use.
    Conrtols as well privacy of items (public or private).
    continue to lib.rs to see how modules are implemented.
    in this module the inline method was introduced.
    */
}
