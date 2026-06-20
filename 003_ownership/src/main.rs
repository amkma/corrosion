use std::string;

fn main() {
    /* Ownership is unique to rust:
       Set of rules that governs memory management */

    let s1 : &str = "one way to string";
    println!("{}",s1);
    /* this is string literal meaning it is stored in stack and is fixed size */

    let s21 = String::from("Another way as well");
    println!("{}",s21);
    /* Here s21 is a variable of fixed length 24-byte 
    (8 for pointer to first character, 8 for size, 8 for capacity)
    but the pointer is what points to the actual data in the heap. */

    let s22 = s21;/* Here it is copied by reference */
    /* to avoid pointer dangling, RUST DROPS THE ASSIGNED VARIABLE
    (in that case, s21) */

    // println!("{}",s21); /* error: 'borrow of moved value: `s21`', won't compile */
    println!("{}",s22);

    /* To Deep Copy "actual cop in heap use clone" */
    let s23 = s22.clone();
    println!("{}",s22);
    println!("{}",s23);

    /* Ownership rules things in heap:
       if an initialized dynamic value is passed into a function, its ownership
       is passed into the callee function, that means when the callee is done; by
       default THE VALUE IS DROPPED AND COULD BE NO LONGER ACCESSED.
       even in the function it was initialy initialized in. */
    let dropedan = String::from("someone else own me");
    take_own(dropedan);
    // println!("{}",dropedan); /* Compile Error */

    /* Here give_own function returns the string. that means the ownership
       is moved from it to the caller (main) function. */
    let gotan = give_own();
    println!("{}", gotan);

    let swp1 = String::from("I come and go");
    let swp2 = take_n_give(swp1);/* gave ownership to 'swp2' */
    println!("{}",swp2);
    /* Ownership prevents dangling pointer, Double Free (freeing pointer twice)
       and memory leak (not freeing a memory that should be freed) */

    
    // let swp3 = swp2.into_bytes();/* convert string to ascii */
    // /*into_bytes consumes it meaning it can not be used again (swp2) */
    // for i in swp3{
    // print!("{} ",i);
    // }
    // println!();

    /* to prevent consuming use as_bytes */
    let swp3 = swp2.as_bytes();
    for i in swp3{
    print!("{} ",i);
    }
    println!();
    println!("{}",swp2);

    /* push_str appends 2 strings */
    let mut hel = String::from("hello ");
    hel.push_str("worldan");
    println!("{}",hel);

    /* Box allows to store things that are usually stored in the stack in the heap */
    let mut xbox :Box<u8> = Box::new(4);
    let ybox :Box<u8> = Box::new(3);

    *xbox = 3;
    /* here we access and modify value by dereferencing (*) */
    assert_eq!(*xbox,*ybox);

    /* Partial Distructing */
    struct Person{
        name:String, /* a heap variable */
        age: Box<u8>,/* a heap variable as well */
    }
    let per1 = Person{
        name: String::from("Sayed"),
        age: Box::new(15)
    };
    let Person {ref age, name } = per1;
    /* Here person is destructured IN NAME ONLY because we used the keyword
       ref (which copies the address not take own) in age */
    println!("age: {} name: {}",age,name);
    println!("per1's age: {}",per1.age);// name gives an error

    /* Borrowing is temporarily taking ownership. */
    /* You can have ONE mutable reference ***OR*** MANY immutable ones */
    /* Here we look at something that is more familiar with C */
    let mut sc = String::from("wazguud");
    // println!("{}",get_length(sc));/* Here is big problem not borrowing */
    
    /* just reference to borrow */
    println!("{}",get_length(&sc));
    println!("{}",sc);/* the owner is still here */

    /* here mut has to be i the whole pipeline for iot to be actually mutable */
    let r1= &mut sc; 
    append_text(r1);
    println!("{}",sc);
    /* we can have only ONE MUTABLE reference in ONE SCOPE */
    {
        let r1= &mut sc; 
        append_text(r1);
        println!("{}",sc);
        /* Since it is another scope you can make in it ONE mutable reference */
    }
    /* For the OR Part in line 94 we can have both actually IF AND ONLY IF
       we don't use the initial ones, in our code the initial are the mutable
       (which can only be one of it btw) we can define immutable (which can be many
       of it btw) if we never use the mutable ever  */
    let rim = &sc;
    println!("{}",rim);
    // println!("{}",r1);/* won't work */

    /* returnung something that is declared in the function scope is a no no
       due to Rust's strict compilation against dangling pointer */
    let dangle = return_dangle();
    println!("{}",dangle);

    let ptr :&String = &dangle;
    println!("Pointer to dangle is {:p}.",ptr);

    /* Another way to make immutable reference */
    let ref ptr2= dangle;// gives warning because didn't use

    /*format is like print but returns the String and no printing */
    let danglee = format!("{}",dangle);
    println!("{danglee}");

    let mut mut_ex:String = String::from("frogman");
    /* can have multiple mutable refs IF you use ONLY THE LATTER DEFINED */
    let pmut1 = &mut mut_ex;
    let pmut2 = &mut mut_ex;

    pmut2.push_str(" can't swim");/* Here no problem */
    // pmut1.push_str(" can swim");/* Here the problem, uncomment to view */
    println!("{pmut2}");
    // println!("{pmut1}"); /* even if reading only */




}

// fn return_dangle()-> &String{ /*N0 */
fn return_dangle()-> String{
    let s:String = String::from("danglny");

    // &s /*won't happen */
    s
}

fn append_text(s:&mut String){
    s.push_str(" my friend");
}


fn get_length(s:&String)->usize{
    s.len()
}

fn take_own(s:String)-> String{
    println!("took own of what states '{}' Successfully1",s);
    s
}

fn give_own()-> String{
    let s = String::from("i give");
    s
}

fn take_n_give(s:String) -> String{
    /* process with s */
    println!("{}",s);

    /* return it (and its ownership) */
    s
}