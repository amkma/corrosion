/* here we can initialize the module without curly braces */
mod back_of_house;
/* here the compiler will search for a .rs file holding THE SAME NAME
as the module name.
that is btw the second way.
please redirect to back_of_house.rs then come back */

/* third way is the same as second but you make a WHOLE DIRECTORY with the same
name of the module */
mod front_of_house;
/* please redirect to front_of_house/mod.rs  */

pub fn eat_at_restaurant() ->String {
    /* call add_to_waitlist with absolute path */
    crate::front_of_house::hosting::add_to_waitlist();
    /* make the whole pipeline public */

    /* call add to waitlist function with relative path */
    front_of_house::hosting::add_to_waitlist();

    "yummy yummy yum yum yum".to_string()
}

/*
Cargo.toml
src
    back_of_house.rs
    front_of_house
        hosting.rs
        mod.rs
        serving.rs
    lib.rs
    main.rs
*/