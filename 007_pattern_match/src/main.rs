/* Pattern Match */
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
    Quart,
}
/* we can assign them values directly but we won't for the example */

fn main() {
    /* if let can be used to prevent bolerplate code to handle each case */
    /* for example */
    let max = Some(5u8);
    // let max: Option<u8> = None; /* that will print nothing */
    if let Some(m) = max {
        /* here is is destructured */
        // assert_eq!(Some(5u8),m); /* this won't work because it is destructured */
        assert_eq!(5u8, m);

        println!("Max is configured and is {}", m);
    }

    let bol0 = true;
    let binary: u8 = match bol0 {
        true => 1,
        false => 0,
    };

    let alphabets = ['a', 'E', 'z', 'x', '5'];
    for ab in alphabets {
        /* here used matches! macro that check if the given value (first parameter)
        matches any of what specified on the second parameter */
        assert!(matches!(ab,'A'..='Z'|'a'..='z'|'0'..='9'));
    }

    #[derive(Debug)]
    enum XZ {
        Foo,
        Bar,
        Qux(u16),
    }
    let v0 = vec![XZ::Foo, XZ::Bar, XZ::Foo];
    let mut count0: u8 = 0;
    for e in v0 {
        if matches!(e, XZ::Foo) {
            count0 += 1;
        }
    }
    println!("Foo existed {count0} times");

    let qux0 = XZ::Qux(25);
    if let XZ::Qux(i) = qux0 {
        println!("man qux holded the value of {}", i);
    }
    println!("qux0 = {:#?}", qux0);

    /* match statement */
    let num0: u8 = 1;
    match num0 {
        1 => println!("One"),
        2 | 3 | 4 | 5 => println!("from two to 5"),
        6..=10 => println!("from six to ten"),
        _ => println!("Out of my field of experience"), /* we have to match every case */
    }

    /* some Patterns */
    struct Point {
        x: i32,
        y: i32,
    }
    let p = Point { x: 5, y: 20 };
    match p {
        Point {
            x, /*similar to x:x */
            y: 0,
        } => println!("point on x-axis,x={x}"),
        Point {
            x: 0..=6,
            y: yy /*doesn't have to be the same name */ @ (10 | 20 | 40),
        } => println!("point on y={yy}"),
        /* if i didn't use y @ i can't print y */
        /* here can't use x must put x @ 0..=6 */
        Point { x: _, y: _ } => println!("point roaming"), /* won't use, so _ */
    }

    /* matching with conditions */
    let num1 = Some(6);
    let split = 5;
    match num1 {
        Some(i) if i < split => println!("First Half, i = {i}"),
        Some(i) => println!("Second Half, i = {i}"),
        None => println!("None"),
    }

    let nums0 = (1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048);
    match nums0 {
        (first, .., last)/* here we ignore all the values in between */ => {
            println!("First is {first}\nLast is {last}")
        }
    }

    /* Ownership outlook */
    let mut str0 = String::from("wazgud");
    let ptr0 = &mut str0;
    println!("{}", ptr0);
    // match ptr0{ /* if here can't use ptr0 no more */
    match &mut *ptr0 {/* here we dereference and borrow from the value itself so we don't
    move the ownership from ptr0 to the match statement */
        value => value.push_str(" vorld"),
    }
    // println!("{}",ptr0)/* won't work if line 107 is utilized, the ownership went to 'value' which is in the match scope */
    println!("{}",ptr0);
}

fn match_coin(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter | Coin::Quart => 25,
    }
}
