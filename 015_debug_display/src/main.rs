use std::fmt::Debug;

fn main() {
    /* Any printable type must implement Debug or Display,
    Debug trait can be implemented using #[derive(Debug)].
    Display is manually implemented. */

    /*
    format!   : write formatted text to [ String ][string]
    print!    : same as format! but the text is printed to the console (io::stdout).
    println!  : same as print! but a newline is appended.
    eprint!   : same as format! but the text is printed to the standard error (io::stderr).
    eprintln! : same as eprint! but a newline is appended.
     */
    let s0 = "hiii";
    let s1 = format!("{} world omgg!", s0); /* is a string */
    println!("s1 = {}", s1);

    /* Debug => {:?} or {:#?} */
    #[derive(Debug)]
    struct _PrintMe(u128);

    println!();
    println!();
    #[derive(Debug)]
    struct Structure(i64);

    // #[derive(Debug)]
    struct Deep(Structure);
    // println!("ugly: {:?}",Deep(Structure(8)));

    /* lets pretify it */
    impl std::fmt::Debug for Deep {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "{}", self.0.0)
        }
    }
    println!("pretty: {:?}", Deep(Structure(8)));

    /* Initialize Struct */
    struct Point {
        x: i32,
        y: i32,
    }

    /* implement the Display trait for it */
    impl std::fmt::Display for Point {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "Display: {} + {}i", self.x, self.y)
        }
    }

    /* implement the Debug trait for it */
    impl std::fmt::Debug for Point {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(
                f,
                "Debug  : Complex {{ real: {}, imag: {} }}",
                self.x, self.y
            )
        }
    }
    let p0 = Point { x: 15, y: -67 };
    println!("p0 -> {}", p0);
    println!("p0 -> {:?}", p0);

    /* New Example */
    struct List(Vec<i32>);

    impl std::fmt::Display for List {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let v = &self.0;
            write!(f, "[")?; /* use ? to handle if error occurs */
            for (index, value) in v.iter().enumerate() {
                if index != 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}: {}", index, value)?;
            }
            write!(f, "]")
        }
    }
    let mut _l0 = List(vec![5, 4, 82, 1, 7, 3]);
    println!("l0 = {}", _l0);
    println!();
    println!();

    /***********************************************************/
    /* Lifetimes.
    Another Kind of generic ensure the references are valid as long as needed.
    Default lifetime of a reference is its scope.
    Most of the time lifetime is implicit and inferred.
    Sometimes lifetime annotations needed.
    A lot of programming languafge doesn,t have this concept.
    if we don't return anything, we don't have to worry about lifetime at all.
    we are dealing with lifetimes when we are dealing with references
    */

    /* A violtaing example for lifetime */
    // let r;               /* --------------+- 'a */
    // {                    /*               |     */
    //     let x =5;        /* -----+- 'b    |     */
    //     r = &x;          /*      |        |     */
    // }                    /* -----+        |     */
    // println!("r: {}",r); /* --------------+     */
    /* Borrow Checker:
    compare scopes to determine wether all borrows are valid.
    Key part of rust ownership system.
    track lifetime of references.
    ensure the value is not accessed after been moved or freed form the memory.
    IMPORTANT: a reference to a value must not outlive the value itself! */

    /* Non viotaing examples: 1 */
    let i = 6;
    {
        let _x;
        _x = &i;
    }
    {
        let _y;
        _y = &i;
    }
    /* 2 */
    let _r = &i;
    /* examples finish */

    /* we are dealing with lifetimes when we are dealing with references */
    fn print_one<'a>(s: &'a i32) {
        /* here we annotating the lifetime of 'a must at least live as long as
        the function iteself. */
        println!("print_one: s is {}", s);
    }
    /* can be mutable reference as well */
    fn add_one<'a>(pi: &'a mut i32) {
        *pi += 1;
    }
    /* Multiple lifetimes */
    fn print_multi<'a, 'b>(x: &'a i32, y: &'a i32) {
        println!("print_multi: x: {}, y: {}", x, y)
    }
    /* return */
    fn pass_x<'lf_r, 'b>(x: &'lf_r i32, _: &'b i32) -> &'lf_r i32 {
        /* the lifetime of returned value must be annotated in the return type
        as well */
        x
    }

    let mut x = 17;
    let y = 50;
    print_one(&x);
    add_one(&mut x);
    print_multi(&x, &y);
    pass_x(&x, &y);

    /* the following function must implement lifetime,
    the returned value must have known lifetime up to a certain point.
    Rust is complaining about the function signature everything here must
    have known lifetime. */
    fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        /* so we say x and y share the same lifetime whatever it is,
        meaning they must be defined in the same scope. */
        if x.len() > y.len() {
            return x;
        }
        y
    }
    /* working example */
    let longestan0;
    let s2 = "long";
    let s3 = "longer";
    longestan0 = longest(s2, s3);
    println!("longestan0 => {}", longestan0);

    /* that will still work too */
    let longestan1;
    let s4 = "long";
    {
        let s5 = "longer";
        longestan1 = longest(s4, s5);
        println!("longestan1 => {}", longestan1);
    }

    /* that will still work too */
    let s4 = "long";
    {
        let longestan1;
        let s5 = "longer";
        longestan1 = longest(s4, s5);
        println!("longestan1 => {}", longestan1);
    }

    // fn invalid_example<'a>()->&'a String{
    //     /*
    //     cannot return reference to temporary value
    //     returns a reference to data owned by the current function
    //     */
    //     &String::from("fool")
    // }

    #[allow(dead_code)]
    fn valid_example0() -> String {
        /* return the calue itself */
        String::from("fool")
    }

    #[allow(dead_code)]
    fn valid_example1() -> &'static str {
        /* &str always has static lifetime, meaning it is valid throughout
        the entire program. */
        "fool"
    }
    
    let s6 = String::from("fool");
    fn valid_example2<'a>(s:&'a str) -> &'a str {
        /* &str always has static lifetime, meaning it is valid throughout
        the entire program. */
        s
    }
    valid_example2(&s6);

    /* struct-wise */
    #[derive(Debug)]
    #[allow(dead_code)]
    struct Borrowed<'a>(&'a i32);

    #[derive(Debug)]
    #[allow(dead_code)] /* allows dead code and not raise a warning */
    struct NamedBorrowed<'a>{
        x:&'a i32,
        y:&'a i32,
    }

    #[derive(Debug)]
    #[allow(dead_code)]
    enum Either<'a>{
        Num(i32),
        /* we don't care about owned values, only references */
        Ref(&'a i32)
    }

    let x0 = 46;
    let y0 = 21;
    let single = Borrowed(&x0);
    let double = NamedBorrowed{x:&x0,y:&y0};
    let reference = Either::Ref(&x0);
    let number = Either::Ref(&y0);
    
    println!("x is borrowed in {:?}",single);
    println!("x and y are borrowed in {:?}",double);
    println!("x is borrowed in {:?}",reference);
    println!("y is *not* borrowed in {:?}",number);

    #[derive(Debug)]
    struct NoCopyType{}

    #[derive(Debug)]
    #[allow(dead_code)]
    struct Example<'a,'b>{
        a:&'a u32,
        b:&'b NoCopyType
    }

    let var_a0:u32 = 76;
    let exomb0:Example;
    {
        let var_b0:NoCopyType = NoCopyType {  };
        exomb0 = Example { a: &var_a0, b: &var_b0 };

        println!("exomb0 = {:?}",exomb0);/* No problem */
    }
    // println!("exomb0 = {:?}",exomb0);/* Big problem, var_b0 is out of scope */

    fn ret_b<'a>(ex:&'a Example) -> &'a NoCopyType{
        ex.b
    }
    let var_b1:NoCopyType = NoCopyType {  };
    let exomb1 = Example { a: &var_a0, b: &var_b1 };
    println!("ret_b(&exomb1) = {:?}",ret_b(&exomb1));

    /* methods have same syntax as functions */
    #[derive(Debug)]
    struct Owner(i32);
    impl Owner{
        fn addone<'a>(&'a mut self){
            self.0+=1
        }
    }
    let mut o0 = Owner(4234);
    o0.addone();
    println!("o0 = {:?}",o0);

    /* in structs you have to add the lifetime in the impl if there is in struct */
    struct ImportantExcerpt0<'a>{
        part:&'a str
    }
    impl ImportantExcerpt0<'_>/*here*/ {
        fn level<'a>(&'a self)->i32
        {
            6
        }
    }

    println!();
    /* another better way in the above example
    since it is &str we can add the static lifetime */
    struct ImportantExcerpt1{
        part:&'static str
    }
    impl ImportantExcerpt1/*here*/ {
        fn level(& self)->i32
        {
            6
        }
    }

    /* Elision: some lifetimes can be omitted (elided (إدغام)) because
    they are so common.
    Three Rules:
    One: Compile assign a lifetime parameter for each parameter that is a reference.
    Two: if there is exactly one input lifetime parameter all outputs are
    assigned that lifetime paramater.
    Three: if there are multiple lifetime paramater BUT one of them is
    "&self" or "&mut self" the lifetime of self is assigned to all output
    lifetime parameters.*/
    
    /* Exomples:
    EXOMB_01:
    fn exomb(s:&str) -> &str
              | first rule applies
              v
    fn exomb<'a>(s:&'a str) -> &str
              | second rule applies
              v
    fn exomb<'a>(s:&'a str) -> &'a str
    
    EXOMB_02:
    fn exomb(s:&str, t:&str) -> &str
              | first rule applies
              v
    fn exomb<'a, 'b>(s:&'a str, t:&'b str) -> &str
              | cannot apply second rule: multiple input lifetimes
              | cannot apply third rule: function not a method
              X
    Must Explicitly annotate teh lifetime parameter

    EXOMB_03:
    fn exomb_method(s:&self, t:&str) -> &str
              | apply first rule
              v
    fn exomb_method<'a, 'b>(s:&'a self, t:&'b str) -> &str
              | apply third rule
              v
    fn exomb_method<'a, 'b>(s:&'a self, t:&'b str) -> &'a str

    /* if we don't return anything, we don't have to worry about lifetime at all */
    */

    /* Static Lifetime:
    - A lifetime that lasts for the entire duration ofo the program.
    - any reference or borrowed value with a static lifetime can be safely used 
    throughout the program.
    - Can be coerced for a shorter lifetime if needed.
    */
    let s7:&'static str = "MY world?!";/* static explicitly */
    let s8 = "Hai hai hai!! :3";/* static by default */
    /* both are exactly the same */
    /* in a trait bound */
    fn generic<T>(x:T)where T:'static{
        println!("OK");
    }

    generic(s7);
    generic(s8);

    let s9:&str;
    {
        let s10 = "i live in read-only memory.";
        println!("s10 = {}",s10);
        s9 = s10;
    }
    println!("s9 = {}",s9);

    /* const and static both live throughout the whole program.
    static exist in one place in memory never change throughout the entire program.
    const is inlined everywhere it is used (no actual storage reuired).
    static can be mut (unsafe).
    const can never be mut.
    */
    static NUM: u32 = 67;
    const  NUMM: u32 = 68;

    fn coerce_static<'a>(_:&'a u32) -> &'a u32{
        &NUM
    }

    {
        let n0 = 9;
        coerce_static(&n0);
        println!("NUM inside the scope of n0: {}",NUM);
        /* doesn't matter it still outlive */
    }
    println!("NUM outside the scope of n0: {}",NUM);
    
    fn print_it0<T:Debug + 'static>(input:T){
        println!("static value passed is: {:?}",input)
    }
    fn print_it1(input:impl Debug + 'static){
        println!("static value passed is: {:?}",input)
    }
    fn print_it2<T:Debug + 'static>(input:&T){
        println!("static value passed is: {:?}",input)
    }
    
    static /* or const both will actually work */ N1:u8 = 8;
    /* remember we want to pas sthe reference */
    print_it0(&N1);/* works */
    print_it1(&N1);/* work */
    print_it2(&N1);/* works */

}
