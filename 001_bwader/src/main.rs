fn main() {
    println!("Hello, world!");

    /* uninitialzed variable gives warning */
    let y: i64;
    /* to silence it append underscore from the left */
    // let _y: i64;

    /* assert_eq! -> if the 2 arguments are not equal it errors and stop executing
    otherwise the program continues*/
    assert_eq!(2 + 2, 4);

    /* a variable in rust is by default immutable (can't be changed) in order to
    change it add keyword mut */
    let mut x: i128 = 1;
    x += 2;
    assert_eq!(x, 3);
    println!("success");

    let outscope = "Hi";
    {
        /*scopes do work here*/
        let inscope = "Man!";
        /* will work */
        println!("{} {}", outscope, inscope);
    }
    /* will not work */
    // println!("{} {}",outscope,inscope);

    /* Shadowing */
    /* a variable can be declared twice in different scopes and in each scope
    it maintains its declaration. */
    let shadow: i32 = 9;
    {
        let shadow: i32 = 67;
        println!("I am inner-> shadow={}", shadow)
    }
    println!("I am outer-> shadow={}", shadow);

    /* shadowing overwrites */
    let mut untertaker = 56;
    untertaker = 78;
    let untertaker = 15;
    // untertaker+=1; // error because it was redclared as immutable

    #[allow(unused_variables)]
    let x = 0;
    // removes warning for unused variables

    /* Destructing */
    /* you can distruct */
    let (x, mut y /*mut here is necessary because we want to mutate y */) = (6, 7);
    y = 9;
    println!("{} {}", x, y);

    /* Don't care */
    let (a, b);
    [a, ..] = [6, 13];
    (.., b) = (5, 7);
    println!("a={} b={} ", a, b);

    let x: i32 = -5; //signed
    let y: u32 = 5; //unsigned
    println!("{} {}", x, y);
    /* if you don't explicitly annotate integer is 32-bit and float is 64-bit */
    let xde: usize; // unsigend architecture dependent
}
