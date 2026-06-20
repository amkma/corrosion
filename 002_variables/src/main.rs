use std::{any::type_name_of_val, collections::btree_map::Range, ops::RangeInclusive};

fn main() {
    /* you can not assign a variable of type to a one of different type */
    let x: i32 = 5;
    let mut y = 5;

    y = x;
    println!("x= {},y= {}", x, x);

    /* you can explicitily cast a number itself
    but in given example you must cast it to u16 */
    let v: u16 = 25_u8 as u16;
    println!("i8::MAX = {}", i8::MAX);

    /* won't work because too presice (f64) */
    // assert_eq!(0.1 + 0.2, 0.3);
    /* cast it to f32 to make it work */
    assert_eq!(0.1_f32 + 0.2_f32, 0.3);
    println!("OK!");
    /* Another way of representation */
    assert_eq!(0.1 as f32 + 0.2 as f32, 0.3);

    /* for loops */
    let mut sum: i32 = 0;
    for i in -3..2 {
        /* That will be from -3 to 1 (2 excluded) */
        sum += i;
    }
    println!("sum = {}", sum);

    /* print alphabet asciis */
    for c in 'a'..='z' {
        /* here 'z' is included because of '=' */
        println!("{}", c as u8);
    }

    assert_eq!((1..5), std::ops::Range { start: 1, end: 5 });
    assert_eq!((1..=5), RangeInclusive::new(1, 5));

    assert!(true && false == false);

    println!("0b0011 & 0b0101 is {:04b}", 0b0011 & 0b0101);
    println!("0b0011 | 0b0101 is {:04b}", 0b0011 | 0b0101);
    println!("0b0011 ^ 0b0101 is {:04b}", 0b0011 ^ 0b0101);

    use std::mem::size_of_val;
    let c1: char = 'غ';
    println!("{}", size_of_val(&c1));
    /* the size of char in rust is so big it holds all the unicode characters */

    let bl: bool = true;
    let mut bi: bool = false || bl;
    println!("{}", bi);

    /*function that returns nothing returns implicitly unit type "()" */
    fn func() {
        println!("ana funcawy!")
    }
    assert_eq!((), func());
    /* unit type holds size of 0 byte in memory */

    let mut xan: u32 = 23u32;
    let yan = {
        let x_squared = x * x;
        let x_cube = x_squared * x;

        /* This expression will be assigned to 'y' (No semicolon).*/
        x_cube + x_squared + x
    };
    let zan = {
        /* Because there is semicolon at end of expression zan will
        return nothing, unit type */
        x + y;
    };
    /* Expression vs Statements
    Expression: a line that holds a certain value
    Statement: Like an assignment line doesn't hold a value*/
    let van = {
        xan += 2 /* That is an assignment (xan = xan + 2) not an expression,
        van is unit type*/
    };

    fn summy(x: u16, y: u16) -> u32 {/* if not unit type explicitily specify the return type */
        x as u32 + y as u32
    }
    /* Note: Priority if same name
        Local variables
        Function parameters
        Items in the current scope (functions, structs, enums, etc.)
        Imported names */
    use std::any::type_name_of_val;
    assert_eq!(type_name_of_val(&summy(1,2)),"u32");

    fn never_return() -> !{
        panic!()/* simply crashes the program */
    }
    // never_return();

    fn yet_to_implement(){
        unimplemented!()/* use when the function is yet to implement */
    }

    fn yet_to_be_done(){
        let _x:i32; /* a variable inside a function must be annotated */
        todo!()/* when there is implementation in function but not done yet */
    }

    let xena = false;
    let jaez = match xena {
        true => "no no no, bad",
        false => "ok good boy"
    };
    println!("{}",jaez);
}
