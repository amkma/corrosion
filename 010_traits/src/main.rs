use std::fmt::{Debug, Display};

fn main() {
    /* traits looks like something class in other languages */
    /* Abstractio: simple exomb: */
    trait Animal {
        fn sound(&self) -> String;

        fn sh1t(&self) -> bool {
            true
            /* implemented by default to any that takes the trait unless overwritten */
        }
    }
    struct Cat;
    struct Sheep;
    impl Animal for Cat {
        fn sound(&self) -> String {
            String::from("meow")
        }
    }
    impl Animal for Sheep {
        fn sound(&self) -> String {
            String::from("woof")
        }
    }

    /* Derivable traits: traits that can be implemented for struct or enum.
    they are called derivable because they can be derived automatically. */
    // #[derive(Debug)]/* Common example */
    /* Traits can be used as parameters for functions */
    fn notify(item: &impl Animal) {
        /* an item that must implement Animal */
        println!("gut! {}", item.sound())
    }
    /* exactly the same as above but more verbose */
    fn notifyy<T: Animal>(item: &T) {
        /* Called trait bound */
        /* <T:Animal> means the generic type must implement the "Animal" trait */
        println!("gut! {}", item.sound())
    }
    /* where clause in case of heavy use of trait bounds */
    fn some_func<T, U>(t: &T, u: &U)
    where
        T: Display + Clone,
        U: Clone + Debug,
    {
    }

    /* we can specify the return to by of a type that implement a trait */
    fn some_funcx<T, U>(t: &T, u: &U) -> impl Animal
    where
        T: Display + Clone,
        U: Clone + Debug,
    {
        Sheep {}
    }

    #[derive(Debug, PartialEq /* for equal ==  */, PartialOrd /* for <, > with or without = */)]
    struct Seconds(u32);
    let one_sec_pls = Seconds(1);
    println!("One second is {:?}", one_sec_pls);
    println!(
        "one_sec_pls == one_sec_pls -> {}",
        one_sec_pls == one_sec_pls
    );
    println!(
        "one_sec_pls > one_sec_pls -> {}",
        one_sec_pls == one_sec_pls
    );

    /* a+b is syntatic sugar for a.add(b), same for mul */
    fn multiply<T: std::ops::Mul<Output = T>>(a: T, b: T) -> T {
        /* means T should hold a variable the implements std::ops::Mul trait*/
        a * b
    }
    println!("multiply(5,6) = {}", multiply(5, 6));
    println!("multiply(4.3,2.9) = {:.2}", multiply(4.3, 2.9));

    /* The FooBar problem */
    struct Foo;
    struct Bar;

    #[derive(Debug)]
    struct FooBar;
    #[derive(Debug)]
    struct BarFoo;

    /* we now want Foo + Bar (Foo.add(Bar)) => FooBar */
    impl std::ops::Add<Bar /* second param */> for Foo /*first Param */ {
        type Output = FooBar; /* here the type of output specified, we'll see it later  */

        fn add(self, _rhs: Bar) -> FooBar {
            FooBar
        }
    }
    /* we now want Foo - Bar (Foo.sub(Bar)) => BarFoo */
    impl std::ops::Sub<Bar /* second param */> for Foo /*first Param */ {
        type Output = BarFoo; /* here the type of output specified, we'll see it later  */

        fn sub(self, _rhs: Bar) -> BarFoo {
            BarFoo
        }
    }
    println!("Foo + Bar = {:?}", Foo + Bar);
    println!("Foo - Bar = {:?}", Foo - Bar);

    /* we can specify a function parameter to take values of things that
    implement a certail trait */
    // fn singsong(a:&impl Animal) -> (){
    fn singsong<T: Animal>(a: &T) -> () {
        /* Same as above */
        let sound = a.sound();
        println!("the animal goes {}", sound);
    }
    singsong(&Sheep); /* it goes woof here */

    /* Trait Object: its a pointer to any type that implements the specified
    trait.
    it is used when the return type is dependent on it implementing a trait
    or not, maybe it is implemented with struct (or enums) that are of
    various size in this case we use the trait since it is a pointer of
    fixed size. */
    /* Brand new example */
    trait MainColor: Debug /* inhereit debug */ {
        fn color(&self) -> String;
    }
    #[derive(Debug)]
    struct Lamborghini {}
    impl MainColor for Lamborghini {
        fn color(&self) -> String {
            String::from("yellow")
        }
    }
    #[derive(Debug)]
    struct Ferrari {}
    impl MainColor for Ferrari {
        fn color(&self) -> String {
            String::from("red")
        }
    }

    fn get_main_car(s: String) -> Box<dyn MainColor> /* dynamicate it (dynamic dispatch) */ {
        match s.as_str() {
            /* since it is made inside the function stack frame it will be destroyed
            make it the problem of the heap. */
            "red" => Box::new(Ferrari {}),
            "yellow" => Box::new(Lamborghini {}),
            _ => panic!(),
        }
    }

    let red_car = get_main_car(String::from("red"));
    println!("get_main_car(\"red\") = {:?}", red_car);
    /* below the compiler will lookup the vtable on runtime to decide which
    function needs to be actually called */
    println!("red_car.color() ={}", red_car.color());

    /* Static Dispatch: the functiom called is known
    Dynamic Dispatch: the function called is determined in runtime */
    /* vtable is a table that contains the pointer of implementation of each method
    in the trait (not struct specified) for a specific type */

    /* Box<T>: only one pointer to the value in the heap
    Box<dyn T>: (a fat pointer) one to the value and one to the vtable for
    the type of the variable */

    /* Associated Types: More flexible than generic types.
    allow to specify a type associated with a trait.
    a trait is allowed to have different associated types for different
    implementing types */
    trait MyTrait {
        type MyType; /* Associated Type */
        fn get_my_type(&self) -> Self::MyType;
    }
    struct MyStruct {}
    impl MyTrait for MyStruct {
        type MyType = u32;
        fn get_my_type(&self) -> Self::MyType {
            67
        }
    }

    /* Brand new exomb */
    trait Bird{
        fn quack(&self) -> String;
    }

    struct Duck;
    struct Swan;

    impl Swan{
        fn fly(&self)->String{
            "the Swan is flying but i fly bedder".to_string()
        }
    }
    impl Duck{
        fn swim(&self)->String{
            "the Duck is swiming but i swim bedder".to_string()
        }
    }
    impl Bird for Duck{
        fn quack(&self) -> String {
            String::from("i am a duck, i can duck")
        }
    }
    impl Bird for Swan{
        fn quack(&self) -> String {
            String::from("i am a swan, i can not swan")
        }
    }
    let birds:[&dyn Bird;3] = [&Swan,&Duck,&Swan];
    /* that is known in compile time */

    for bird in birds{
        println!("{}",bird.quack());
        /* can't bird.fly() or bird.swim() because they are struct specified */
    }

    fn static_dispatch<T:Bird>(a:T){
        /* will be converted to the proper type in compile time */
        a.quack();
    }

    fn dynamic_dispatch(a:&dyn Bird){
        /* will be handled in runtime */
        a.quack();
    }
    
    impl MyTrait for u32{/*it is possible to apply made trait to standard stuff */
        type MyType = u32;
        fn get_my_type(&self) -> Self::MyType {
            55
        }
    }

}
