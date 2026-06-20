use library::eat_at_restaurant;

/* please reroute to lib.rs */
/* Welcome Back after the detour */
/* Binary crate can't know what is in the library crate,they are separated,
 we have to explicitly declare modules here in order to use it */
mod front_of_house;
fn main() {
    println!("{}",front_of_house::hosting::seat_at_table());
    println!("{}",eat_at_restaurant());
    
}
