fn main() {
    let _t0: (u8, char) = (8, 'f');
    println!("_t0 = {:?}", _t0);

    /* You can have nested tuples as well. */
    let _t1 = ('x', ("sa", 966));
    println!("_t1 = {:?}", _t1);

    /* Destructuring */
    let (x, (y, z)) = _t1;
    println!("x = {x}\ty={y}\tz={z}");
    /* _t1 is still there */
    println!("_t1 = {:?}", _t1);

    /* can be used as function parameter and return value */
    println!("sum_mult((5,-6)) = {:?}", sum_mult((5, -6)));

    /* */
    /* Struct */

    let mut u1 = User {
        name: String::from("Johnson"),
        age: 140,
        // mut age: 140, /* can't enable mutation on a single field must the whole struct */
        female: false,
        blood_type: String::from("Multiple"),
        height: 5000f32,
    };
    u1.name += " and Johnson";
    println!("u1: {:?}", u1);
    /* functions can return struct */
    println!("ux: {:?}", build_person("son".to_string(), 8));

    /* Struct update syntax */
    let u2 = User {
        name: "daughter".to_string(),
        ..u1
    };
    println!("u2: {:?}", u2);

    /* Tuple Struct */
    #[derive(Debug)]
    struct Point(i32, i32, i32);
    struct RGB(u8, u8, u8);

    let white = RGB(255, 255, 255);
    let centre = Point(0, dbg!(30 * 0), 0);

    /* and then there is unit-like structs */
    /* destructuring tuple struct */
    let Point(x, y, z) = centre;
    println!("x = {x},y = {y},z = {z}, centre = {:?}", centre);

    /* Print output */
    dbg!(&centre); /* that will print in stderr not stdout */

    /* */

    /* Enums */
    enum IPaddress {
        v4(String), /* not v4:String */
        v6(String),
    }
    let lb_v4 = IPaddress::v4(String::from("127.0.0.1"));
    /* can hold one instance of it only */
    let lb_v6 = IPaddress::v4(String::from("::1"));

    /* enum enumaration manipulation */
    #[derive(Debug)] /* to be able to print */
    enum numbre {
        suix = 6,
        sevven,
        tweny = 20,
    }
    println!("suix: {:?}", numbre::suix as i32);
    println!("sevven: {:?}", numbre::sevven as i32);
    println!("tweny: {:?}", numbre::tweny as i32);

    #[derive(Debug)] /* to be able to print */
    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }

    let msg1 = Message::Move { x: 1, y: -1 }; /* identifier is mandatory */
    let msg2 = Message::Write(String::from("wazap world!"));
    println!("msg1= {:?}, msg2 = {:?}", msg1, msg2);

    /* if let (yet to be explained) */
    if let Message::Move { x: a, y: b } = msg1 {
        assert!(a == -b);
        println!("a = {a},b = {b}");
    } else {
        panic!();
    }

    /* Rust has NO NULL*/
    /* Instead, Option in enum like follows */
    /* it is something like that */
    // enum Option<T> {
    //     None,
    //     Some(T),
    // }
    let seven = plus_1(Option::Some(6));
    /* putting Option:: is optional ;) */
    let no = plus_1(None);
    println!("seven: {:?}, no: {:?}",seven,no);
}

fn plus_1(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        /* Now we are able to return none */
        Some(i) => Some(i + 1),
        // Some(i) => i + 1, /* Not possible due to specified return value */
    }
}

fn sum_mult(y: (i32, i32)) -> (i32, i32) {
    (y.0 + y.1, y.0 * y.1)
}

#[derive(Debug)]
struct User {
    name: String,
    age: u8,
    female: bool,
    blood_type: String,
    height: f32,
}

fn build_person(name: String, age: u8) -> User {
    User {
        name, /* a shortcut instead of name:name  */
        age,
        female: false,
        blood_type: String::from("Multiple"),
        height: 5000f32,
    }
}
