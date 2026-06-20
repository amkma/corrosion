fn main() {
    /* Closures are like lambda functions in python.
    Anonymous functions that are able to capture values from the scope
    in which they are defined.
    can be defined inline.
    Doesn't require type annoatation.
    can take ownership of value using the move keyword.
    */

    /*
    Fn Traits: traits that defines signature for closures/functions.
    describe type, number of arguments and return type.
    FnOnce: called once, can take ownership of value.
    FnMut: can be called more than once, can mutate captured values.
    Fn: can't take ownership, can't mutate, can't capture anything from its environment.
    */

    let n0 = 3;
    let closan = |val| val + n0;
    let closan_annot = |val: i32| -> i32 { val + n0 };
    /* both are same */
    println!("closan(64) = {}", closan(64));
    println!("n0 = {}", n0);

    let uno = || 1;
    println!("wahed = {}", uno());

    /* closures can capture by moving or borrowing
    (T, &T, &mut T)
    Captured values are values not called by the function but are used in it.
    */
    let color0: String = "reaowd".to_string();
    let printawy0 = /*move : commented so we able to use it again*/
     || println!("color: {}",color0);
    printawy0();
    printawy0();
    let _reborrow = &color0;
    println!("color0 = {}", color0);

    /* remember: you can have one mutable reference OR multiple immutable reference
    in a specified scope. unless not used*/
    let mut count0 = 0;
    let mut inc = move || {
        /* with move keyword it will get copy of count not count itself.
        meaning inc will have its own count. */
        count0 += 1;
        println!("count0 = {}", count0);
    };

    inc();

    let _reborrow = &count0;

    inc();

    /* can make one mut reference if the immutable will never be used again. */
    let _count_reborrowed = &mut count0;
    inc();
    /* count is the same */
    println!("count0 = {}", count0);

    /* */
    fn own0<T>(_x: &T) {}
    let movable0 = Box::new(67);
    let consume0 = || {
        println!("movable0 = {:?}", movable0);
        own0(&movable0);
    };
    /* if want to use consume0 twice, must &T */
    consume0();
    consume0();

    /* the same example above again but with move keyword and no &*/
    fn own1<T>(_x: T) {}
    let movable1 = Box::new(67);
    let consume1 = move || {
        println!("movable1 = {:?}", movable1);
        // own1(movable1);
    };
    /* if want to use consume1 twice, must add move keyword and/or remove own1 */
    consume1();
    consume1();
    /* can't use movable1 again since it is moved to consume1 */
    // println!("movable1 = {:?}",movable1);

    let example_closure = |x| x;
    println!(
        "example_closure(\"xacly\".to_string()) = {}",
        example_closure("xacly".to_string())
    );
    /* example_closure can't be used on integer */
    // example_closure(3);/* Expected String, Found integer. */
    /*
    Fn     : use captured alue by reference (&T)
    FnMut  : use captured value by mutable reference (&mut T)
    FnOnce : use captured value by value (T),
    FnOnce only guarantees: Can be called at most once.

    Hierarchy:
    Fn
    ⬇
    FnMut
    ⬇
    FnOnce
    each one implements all above it
    */
    fn fn_once<F>(func: F)
    where
        F: Fn(usize) -> bool,
    {
        println!("func(3) = {}", func(3));
        println!("func(4) = {}", func(4));
    }
    let v0 = vec![1, 2, 3];
    fn_once(|z| z == v0.len());

    /* example */
    let mut s0: String = String::new();
    /* the following closure just pushes string to s0 */
    let update_string = |stri| s0.push_str(stri);
    exec(update_string); /* can be called only once because the value went to it */

    fn exec<'a, T: FnMut(&'a str) -> ()>(mut f: T) {
        f("hello")
    }
    println!("s0 = {}", s0);

    /*********** HEAVY EXAMPLE *************/
    /* Fill in the blank */

    // A function which takes a closure as an argument and calls it.
    // <F> denotes that F is a "Generic type parameter"
    fn apply<F>(f: F)
    where
        // The closure takes no input and returns nothing.
        F: FnOnce(),
    {
        f();
    }

    // A function which takes a closure and returns an `i32`.
    fn apply_to_3<F>(f: F) -> i32
    where
        // The closure takes an `i32` and returns an `i32`.
        F: Fn(i32) -> i32,
    {
        f(3)
    }

    use std::mem;

    let greeting = "hello";
    // A non-copy type.
    // `to_owned` creates owned data from borrowed one
    let mut farewell = "goodbye".to_owned();

    // Capture 2 variables: `greeting` by reference and
    // `farewell` by value.
    let diary = || {
        // `greeting` is by reference: requires `Fn`.
        println!("I said {}.", greeting);

        // Mutation forces `farewell` to be captured by
        // mutable reference. Now requires `FnMut`.
        farewell.push_str("!!!");
        println!("Then I screamed {}.", farewell);
        println!("Now I can sleep. zzzzz");

        // Manually calling drop forces `farewell` to
        // be captured by value. Now requires `FnOnce`.
        mem::drop(farewell);
    };

    // Call the function which applies the closure.
    apply(diary);
    // `double` satisfies `apply_to_3`'s trait bound
    let double = |x| 2 * x;
    println!("3 doubled: {}", apply_to_3(double));

    /* har example end */
    /* the trait (Fn, FnMut, FnOnce) determines what the closure does with
    the captured value, the move keyword specifies how the closure capture it
    (take ownership or not).
    In other way, Fn Traits needs you to know what the closure is doing with
    captured values, move keyword does not */
    let mut s1 = String::new();
    let update_string01 = |stri| {
        s1.push_str(stri);
        s1.clone()/*in order to use it again */
    };

    exec01(update_string01);
    fn exec01<'a, F:FnOnce(&'a str)->String>(f:F){
        f("hailowww!");
    }
    println!("s1 = {}",s1);

    /* Can call functions and closures */
    fn call_me<F:Fn()>(f:F){
        f();
    }
    fn function(){
        println!("i am functian");
    }
    let closure0 = || println!("i am a a closure");
    call_me(closure0);
    call_me(function);

    /* return a closure */
    fn ret_closure0()-> Box<dyn Fn(i32)->i32>{/*or impl Fn(i32)->i32 */
        let num = 19;


        Box::new(move |x| x + num) /* if impl Fn(i32)->i32, then no Box */
        /* move here is mandatory so the closure owns num */
    }
    let fn_plain0 = ret_closure0();
    println!("fn_plain0(48) = {}",fn_plain0(48));

    /* different returns */
    fn closure_factory0(x:i32)-> Box<dyn Fn(i32)->i32>
    /* here dynamic dispatch is the only way */{
        let num = 58;
        if x < 1{
            Box::new(move |x| x + num)
        }
        else{
            Box::new(move |x| x + num)
            /* although both closures are identical they are stored in
            different locations in memory, so they are different.
            so dynamic dispatch. */
        }
    }
    


}
