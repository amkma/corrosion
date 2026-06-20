mod /* module */ front_of_house{
    pub mod hosting{
        pub fn add_to_waitlist(){}
        pub fn seat_at_table(){}
    }
    pub mod serving{
        pub fn take_order(){}
        pub fn serve_order(){}
        pub fn take_payement(){}
        pub fn complain(){}
    }
}

mod back_of_house{
    fn fix_incorrect_order(){
        cook_order();

        /* various ways to call */
        /* using super */
        super::front_of_house::serving::serve_order();
        /* yeah man the other two methods are below */
    }
    fn cook_order(){}
}

pub fn eat_at_restaurant(){
    /* call add_to_waitlist with absolute path */
    crate::front_of_house::hosting::add_to_waitlist();
    /* make the whole pipeline public */

    /* call add to waitlist function with relative path */
    front_of_house::hosting::add_to_waitlist();
}