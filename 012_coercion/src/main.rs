use core::fmt;
use std::{convert, fmt::write};

fn main() {
    /* Type Coercion (إكراه) is forcing the data from one type to another.
    use "as" keyword*/

    /* when coercing a value to a type its maximum is smaller than the value,
    it substracts (or add) the value with (T::MAX + 1) until it is in the range wanted */

    /* example */
    // let x0: u16 = 1000;
    // let a1 = x0 as u8;

    /* better yet */
    #[allow(overflowing_literals)]
    let a1 = 1000 as u8;

    println!("a1 = {}", a1);
    println!(
        "how_is_it_processed(1000, 256) = {}",
        how_is_it_processed(1000, 256)
    );

    let x1: i8 = -1;
    let a1 = x1 as u64;
    /* here it will add u64::MAX + 1 until the value fits the range */
    println!("a1 = {}", a1);

    let dec0 = 3.141_f32;
    let integer0: u8 = dec0 as u8;
    let c1: char = dec0 as u8 as char; /* chain casting */

    /* when casting from float to int, if the floating point value
    exceeds the upper bound oris less than the lower bound,
    the returned value will be equal to the bound crossed */
    println!("-1.25 as u8 = {}", -1.25 as u8);
    println!("999.12 as u8 = {}", 999.12 as u8);

    /* to avoid that, use unsafe block (will coerce) */
    unsafe {
        println!(
            "300.213_f32.to_int_unchecked::<u8>() = {}",
            300.3_f32.to_int_unchecked::<u8>()
        );
        println!(
            "-300.213_f32.to_int_unchecked::<u8>() = {}",
            (-300.3_f32).to_int_unchecked::<u8>()
        );
        println!(
            "f32::NAN.to_int_unchecked::<u8>() = {}",
            f32::NAN.to_int_unchecked::<u8>()
        );
    }

    /* From/Into Conversion.
    Traits.
    Can convert from/into structs (custom types).
    implementing From will give us Into implementation for free!  */
    #[derive(Debug)]
    struct Number {
        value: i32,
    }

    impl From<i32>/* mandatory */ for Number {
        fn from(value: i32) -> Self {
            // Number { value: value } /* same as bellow */
            Number { value }
        }
    }

    let num0 = Number::from(67);
    println!("num0 = {:?}",num0);

    let num1:Number = 420i32.into();/* have to explicitly annotate the type */
    println!("num1 = {:?}",num1);

    /* Another Example */
    let s0 = "convert that to String.";
    let sc1 = String::from(s0);
    let sc3 = s0.to_string();
    /* the new one */
    let sc2:String = s0.into();

    /* want to cast from char to i32 => char -> u32 -> i32 
    because i32 is not implemented from/into char, but u32 and some others are */
    let convert0:u32 = '5'.into();
    let convert1:u32 = convert0.into();

    println!("convert1 = {}",convert1);

    /* Something Errorish */
    use std::fs;
    use std::io;
    use std::num;

    enum CliError{
        IoError(io::Error),
        ParseError(num::ParseIntError)
    }

    impl From<io::Error> for CliError{
        fn from(value: io::Error) -> Self {
            CliError::IoError(value)
        }
    }

    impl From<num::ParseIntError> for CliError{
        fn from(value: num::ParseIntError) -> Self {
            CliError::ParseError(value)
        }
    }

    fn open_an_parse_file(filename:&str)->Result<i32,CliError>{
        /* here we test different type of errors, the two in CliError */
        /* ? returns error and stop executing if something happened,
        in our case it converts io::Error to CLiError */
        let contents: String = fs::read_to_string(&filename)?;
        /* num::ParseIntError -> CliError */
        let num: i32 = contents.trim().parse()?;
        Ok(num)
    }

    /* TryFrom and TryInto are used in fallible conversions and return Result type
    value instead of plain value */
    let n:i64 = 716;
    let n:u8 = match n.try_into(){
        Ok(n)=>n,
        Err(n)=>{
            println!("Error happened couldn't convert into");
            0
        }
    };
    println!("n = {}",n);
    
    /* checks if the number is even and return error if not */
    #[derive(Debug,PartialEq)]
    struct EvenNum(i128);
    impl TryFrom<i128> for EvenNum{
        type Error = ();/* here we specified the return type in case of error to
        be unit type. */

        fn try_from(value: i128) -> Result<Self, Self::Error> {
            if value % 2 == 0{
                return Ok(EvenNum(value));
            }
            else {
                return Err(());
            }
        }
    }
    /* try_from and try_into usage */
    println!("EvenNum::try_from(8) = {:?}",EvenNum::try_from(8));
    println!("EvenNum::try_from(5) = {:?}",EvenNum::try_from(5));

    let en0:Result<EvenNum, ()> = 68.try_into();
    let en1:Result<EvenNum, ()> = 67.try_into();
    println!("en0 = {:?}",en0);
    println!("en1 = {:?}",en1);

    /* You can convert any type into string if fmt::Display is implemented
    for it */
    struct Point{
        x:i32,
        y:i32
    }
    impl fmt::Display for Point{
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            /* write! works like print but it wirte in a specified buffer
            in our case -> f */
            write!(f, "the point is ({},{})",self.x,self.y)
        }
    }

    let orin = Point{x:0,y:0};
    /* convertion */
    println!("orin.to_string() = {}",orin.to_string());
    println!("format!(\"{{}}\",orin) = {}",format!("{}",orin));
    println!("orin = {}",orin);

    /* To use from_str, you have to introduce the following trait to
    the current scope */
    use std::str::FromStr;
    let parsed0:i32 = "5".parse().unwrap();
    /* why do we use unwrap with parse and some other built-in functions:
    that is because the process itself return error or value so we have to
    unwrap to get the actual value if the process succeeded. 
    there are some other functions as well:
    .unwrap(), .expect("..."), .match ..., .if let ... and .unwrap_or(...)*/
    let parsed_turbo0 = "67".parse::<i32>().unwrap();
    /* turbofish (another way to explicitly annotate the type) */
    let from_str = <i32>::from_str("5").unwrap();
    let sum0 = parsed0 + parsed_turbo0 + from_str;
    println!("sum0 = {}",sum0);



}

/* Note: that example only handles substraction for simplicity.
and not all of them as well. */
fn how_is_it_processed(mut value: i128, tmax_plus_one: i128) -> i128 {
    /* loops on the value where it is still bigger than tmax_plus_one. */
    while value > tmax_plus_one {
        /* substract until condition is no more true */
        value -= tmax_plus_one
    }
    value
}
