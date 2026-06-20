/* because we already declared it in lib.rs no need to redeclare it */

fn fix_incorrect_order() {
    cook_order();

    /* various ways to call */
    /* using super */
    super::front_of_house::serving::serve_order();
    /* yeah man the other two methods are below */
}
fn cook_order() {}
