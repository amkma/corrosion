use std::any::type_name;

fn main() {
    /* Compound Types are data types that are made of other datatypes */
    /*
    String: mutable, Heap, Owns its data
    &str: immutable, Stack, Doesn't own its data
    */

    /* Parting */
    let mut s: String = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("{hello} {world}");

    /* can't use str alone must accompany it with &, because of harcoding */
    let _st: &str = "you";
    // let st:str = "you";/*compile error */
    /* we can use str with Box */
    let stri: Box<str> = "wazgud, vorld".into();
    /* into() converts the data into the datatype specified in the annotation */
    println!("{}", stri);
    println!("{}", &stri);
    /* Both works */

    /* of type String is mutatable */
    s.push('n'); /* push adds one char only push_str for strings */
    println!("{s}");

    /* replace to replace in string */
    let mut statement = String::from("The best team in spain is Real Madrid");
    statement_corrector(&mut statement);
    println!("{statement}");

    /* In concatenation we use + to concat string but the first statement
    SHOULD be String while all right to it MUST be string slices (str). */
    let word_1: String = String::from("rush");
    let word_2: String = String::from("hour");

    // let two_w:String = word_1 +" "+ word_2.as_str(); /* will work, usable */
    /* a reference to string can be infered to string slice */
    let two_w: String = word_1 + " " + &word_2;
    /* Question: after this line, what did ownership do here?
    what variable(s) can't we use anymore?
    the ownership of the string "rush" is moved from word_1 to two_w which means
    word_1 is now useless, however we can still use word_2 because we took a copy
    from it when we used as_str(). */
    println!("{two_w}");
    // println!("{word_1}");
    println!("{word_2}");

    /* there is 2 ways to convert from &str to String */
    use std::any::type_name_of_val;
    let ss: &str = "i am originally &str";
    println!(
        "{} type: {}",
        ss.to_string(),
        type_name_of_val(&ss.to_string())
    );
    println!(
        "{} type: {}",
        String::from(ss),
        type_name_of_val(&String::from(ss))
    );
    println!(
        "{} type: {}",
        ss.to_owned(),
        type_name_of_val(&ss.to_owned())
    ); /* Not recommended, more general */

    /* a reference to a string will be infered as &str */
    let sss = "i am originally String".to_string();
    let sss1 = sss.as_str();
    println!(
        "{} type: {}",
        sss1,
        type_name_of_val(&sss1)
    );
    
    print!("\x73\x74\x6f\x70 u can get a new line with \\n \n");
    println!(r"there are raw strings as well\n");

    /* String Index */
    let slicer:String = String::from("hello ma name is johnny");
    /* to get a single character you have to use slice index
       there is no other way to it */
    // println!("{}",&slicer[0]);/* won't work */
    let first_slice = &slicer[0..1];
    /* if no & it gives the error:
       the size for values of type `str` cannot be known at compilation time */
    println!("{}, type: {}",first_slice,type_name_of_val(&first_slice));/* "h" that is a &str */
    /* ascii character take 1 byte, unicode take 3 sometimes 4 bytes. */

    let unic:String = String::from("hi,中国");
    /* 中 will take 3 bytes */
    println!("{}",&unic[3..6]);

    /* iterate on chars */
    for c in "你好,世界".chars(){
        print!("{c}  ")
    }
    print!("\n");

    /*******************************************************************/
    /* ARRAYS */
    let arr1:[u32;5] = [15,36,87,35,15];
    assert!(arr1.len() == 5);
    println!("len of arr1: {}",arr1.len());

    /* type specifying is optional */
    let arr2:[_;3] = [12,3,43];/* But all must be the same */
    
    /* add multiple same values at one time (syntaxilly) */
    let arr3:[u32;67] =  [1;67];
    println!("len of arr3: {}",arr3.len());

    /* Acessing element */
    println!("arr2[1]= {}",arr2[1]);
    /* using get(index).unwrap(); is safer */
    println!("arr2[1]= {}",arr2.get(1).unwrap());
    /* it returns an Option<> type */
    /* Out of Bound == Panic */

    /* Slicing */
    let sarr1: &[i32] = &arr2[0..1];

    /* Slice is a 2 word (in 64-bit architecture: 2*8 = 16 bytes) where first word
    is the pointer to the first index in the slice and the second word is the 
    length of the slice */
    println!("size of sarr1: {} bytes",size_of_val(&sarr1));

    /* Clear String but have the same capacity. */
    s.clear();
    println!("s={}",s);




}

fn statement_corrector(s: &mut String) -> () {
    /* replace creates a new string */
    *s = s.replace("Real Madrid", "Barcelona");
    /* dereference then put the new data */
}
