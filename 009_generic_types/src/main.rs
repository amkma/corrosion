fn main() {
    /* Unlike Concrete types, Generic types are more flexible.
    they are placeholders for concrete types */
    struct A; /* concrete */
    struct S(A); /* concrete */
    struct SGen<T>(T); /* generic */

    fn reg_fn(_s: S) {}
    fn gen_spec_t(_s: SGen<A> /* concrete */) {}
    fn gen_spec_i32(_s: SGen<i32> /* still concrete */) {}
    fn generic<T>(_s: SGen<T>) {}

    /* application to above */
    /* concrete */
    reg_fn(S(A));
    gen_spec_t(SGen(A));
    gen_spec_i32(SGen(6));

    /* explicitly specifying type parameter for generic */
    generic::<char>(SGen('x'));
    /* its here specified, you can't put data type other than the one specified */

    /* implicitly specifying type parameter for generic */
    generic(SGen(5.679213));

    /* a generic sum function */
    // fn sum<Tot>(a:Tot,y:Tot)->Tot{/* it can be anything but its T by convention */
    fn sum<T: std::ops::Add<Output = T>>(a: T, y: T) -> T {
        /* to be able to use the '+' sign we have to use the add trait */
        a + y
    }

    println!("{}", sum(5, 2));
    println!("{}", sum(3u8, 7u8));
    println!("{}", sum(4.16, 3.12));
    // println!("{}",sum(4, 3.12));/* won't work */
    /* Generic in structs */
    struct Point<T> {
        x: T,
        y: T,
    }
    let p1 = Point { x: 3.14, y: 2.78 };
    let p2 = Point { x: 35, y: 21 };

    /* for different generic types */
    #[derive(Debug)]
    struct Ha<T, U> {
        /* they can also hold the same types */
        x: T,
        w: U,
    }
    let h1 = Ha {
        x: 5.13,
        w: "wazgud".to_string(),
    };
    let h2 = Ha { x: '2', w: 2 };

    /* generic and impl */
    struct Val<T> {
        val: T,
    }
    impl<T> Val<T> {
        fn value(&self) -> &T {
            /* since i don't own the struct just a pointer,
            i can't just return it so i return a pointer to it */
            &self.val
        }
    }
    let v1 = Val {
        val: "hello my is johnny i from brazil".to_string(),
    };
    let v2 = Val { val: 6.7 };

    println!("v1 holds {:?}", v1.value());
    println!("v2 holds {:?}", v2.value());

    /* the mixup problem */
    /* Using the struct Ha implemented above */
    impl<T, U> Ha<T, U> {
        fn mixup<V, W>(self, second: Ha<V, W>) -> Ha<T, W> {
            /* because the generics may be different (the first and the second
            instant of the struct    ) */
            /* move ownership for simplicity (no &) */
            /* take the first from the caller and the second from the passed
            and return the struct result */
            Ha {
                x: self.x,
                w: second.w,
            }
        }
    }
    let h3 = h1.mixup(h2);
    println!("h3 = {:?}", h3);
    // println!("h2 = {:?}",h2);/* no can't do */
    /* specified generic problem */
    impl Point<f64> {
        fn distance_from_origin(&self) -> f64 {
            (self.x.powi(2) + self.y.powi(2)).sqrt()
        }
    }
    let p3 = Point { x: 3.0, y: 19.0 };
    println!("distance from p3 to origin = {}", p3.distance_from_origin());

    /* sizes */
    struct Array<T, const N: usize> {
        data: [T; N], /* an instance of it holds array of length N from data type T */
    }
    let ints :[Array<i16/*type of each element */,
    3/*size of each array */>;
    4/*number of arrays in that variable (ints) */]=[
        Array{
            data:[5,6,7]
        },
        Array{
            data:[4,5,6]
        },
        Array{
            data:[3,4,5]
        },
        Array{
            data:[7,6,7]
        },
    ];
    /* all the elements must be of the same type */
    /******************************************/
}
