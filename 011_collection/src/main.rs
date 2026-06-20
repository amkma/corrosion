use std::time::Duration;
use std::{thread, vec};

fn main() {
    let mut s0: String = String::from("Hello, world!");

    /* take a small reference */
    let slice0: &str = &s0[0..=4];
    println!("slice0 = {}", slice0);

    /* take a reference */
    let slice1: &mut String = &mut s0;
    // let mut slice1=  s0; /*that works as well but s0 is no more usable */
    slice1.push('!');
    println!("slice1 = {}", slice1);

    let cs0 = s0.chars();
    for c in cs0 {
        print!("{}  ", c);
    }
    println!();

    use utf8_slice;
    let s1 = "Man 🤣😍 kl";
    let haha = utf8_slice::slice(s1, 4, 5);
    /* takes the character only regardless of the size */
    println!("{}", haha);

    let mut s2 = String::new();
    s2.push_str("hello");
    let v0: Vec<u8> = vec![104, 101, 108, 108, 111];
    let h1 = String::from_utf8(v0) /*returns a result so unwrap it */
        .unwrap();
    println!("h1 = {}, s2 = {}", h1, s2);

    /* String has 3 data: pointer to first address,
    length of current data and its capacity */
    let mut s3 = "hell".to_string();
    print!("s3 = {}\t", s3);
    print!("s3.capacity() = {}\t", s3.capacity()); /* allocate more */
    println!("s3.length() = {}", s3.len());
    /* capacity increases when exceeded */
    s3.push_str("oheelo00");
    print!("s3 = {}\t", s3);
    print!("s3.capacity() = {}\t", s3.capacity()); /* allocate more */
    println!("s3.length() = {}", s3.len());

    /* Insert with_capacity() */
    let mut s4 = String::with_capacity(9_000);
    /* here the initial capacity is user-defined */
    s4.push_str("wazgud i am s4");
    print!("s4 = {}\t", s4);
    print!("s4.capacity() = {}\t", s4.capacity());
    println!("s4.length() = {}", s4.len());

    /* Sleep a bit */
    // thread::sleep(Duration::from_secs(10));

    /* Vector: Dynamically sized arrays.
    allocated on heap contiguously.
    All elements must be of the same type.
    String is a actually a vector of chars.
    vec! */

    /* Initializing a vector from an array */
    let arr: [u8; 3] = [4, 5, 6];
    let mut v1 = Vec::from(arr);
    /* Another one */
    let v10: Vec<u8> = arr.into(); /* here the type must be explicitly annotated */

    /* for strings */
    let v11 = s0.into_bytes(); /* converts automatically into u8  */

    println!("v1 = {:?}", v1);
    /* arr can still be used */
    println!("arr = {:?}", arr);

    /* Initializing Dircetly */
    let v2: Vec<u8> = vec![6, 7, 8];
    // let v2:Vec<u8> = vec!(6,7,8); /* would work too */
    println!("v2 = {:?}", v2);

    /* not proper way */
    let v3: Vec<[u8; 3]> = vec![arr];
    /* meaning each element in this vector is an array of u8s with size 3 */
    println!("v3 = {:?}", v3);

    /* another way to properly initialize */
    let mut v3 = Vec::new();
    for i in &v2 {
        v3.push(*i + 7);
    }
    println!("v3 = {:?}", v3);

    /* pop */
    let popped0 = v1.pop();
    println!("popped0 = {:?}", popped0);

    /* push */
    v1.push(67);
    println!("v1 = {:?}", v1);

    /* extend v1 with elements from v3 */
    v1.extend(&v3);
    println!("v1 = {:?}", v1);

    let v4: Vec<u128> = [6; 7].into_iter().collect(); /* [6, 6, 6, 6, 6, 6, 6] */
    println!("v4 = {:?}", v4);

    for _ in 0..3 {
        v1.pop();
    }
    /* v1 = [4, 5, 67] */
    for i in 0..8 {
        /* from 0 to 4 */
        print!("{:?}\t", v1.get(i)); /* returns none if out of bound */
        /* .get() is more safer than direct access */
        match v1.get(i) {
            /* if the iindex hold a number increment it by 2 */
            Some(e) => v1[i] = e + 1,
            /* if there is no item in the index add one */
            None => v1.push(i as u8 + 4),
        }
    }
    println!();
    println!("v1 = {:?}", v1);

    /*  */
    let mut v5 = vec![9, 8, 7];
    /* slice */
    let sv0 = &v5[0..2];
    println!("sv0 = {:?}", sv0);
    // sv0.push(6);/* won't work */
    /* pointer to vector */
    let pv0 = &mut v5;
    pv0.push(6); /* can modify with the &mut Vec */
    print!("pv0 = ");
    for i in 0..pv0.len() {
        print!("{:?}\t", pv0.get(i))
    }
    println!();

    /* can specify initial capacity */
    let mut v6 = Vec::with_capacity(8);
    for i in [2, 8, 9, 15] {
        v6.push(i);
    }
    println!("v6 = {:?}", v6);

    /* must put distinct types in vector */
    enum IPAddr {
        v4(String),
        v6(String),
    }
    let v7 = vec![
        IPAddr::v4("127.0.0.1".to_string()),
        IPAddr::v6("::1".to_string()),
    ];

    /* using traits */
    trait IP {
        fn display(&self);
    }
    struct V4(String);
    struct V6(String);
    impl IP for V4 {
        fn display(&self) {
            println!("{}", self.0)
        }
    }
    impl IP for V6 {
        fn display(&self) {
            println!("{}", self.0)
        }
    }
    let v8: Vec<Box<dyn IP>> = vec![
        /* you have to explicitly annoatate type here */
        Box::new(V4(String::from("192.168.1.1"))),
        Box::new(V6(String::from("fe80::1"))),
    ];
    for ip in v8 {
        ip.display();
    }

    /* Hashmaps: A colection.
    Key-value pair.
    Allocated on the Heap.
    Unordered.
     */
    use std::collections::HashMap;
    let mut hm0 = HashMap::new();
    /* all keys must be of the same type, same to values */
    hm0.insert("Messi", 1);
    hm0.insert("Salah", 2);
    hm0.insert("Ronaldo", 3);
    hm0.insert("Anaconda", 4);

    let mess = hm0.get("Messi");
    if let Some(rank) = mess {
        println!("Messi Rank is {:?}", rank);
    }
    /* can still use mess */
    println!("Messi Rank is {:?}", mess);

    /* another way to get (directly) */
    let sal = hm0["Salah"];
    println!("Salah Rank is {:?}", sal);

    /* check if even the key is there */
    if hm0.contains_key("Ronaldo") {
        println!("Surprisingly, Ronaldo is on the list, may be its the phenomena");
    }

    /* Remove a value */
    hm0.remove("Anaconda");
    hm0.remove("Anacondaa"); /* keys doesn't exist but it is still working */

    /* iteration */
    for (key, val) in hm0 {
        println!("{}\t: {}", key, val);
        /* order is randomized, because hasmaps are unordered */
    }

    let teams = [("Argentina", 1), ("Spain", 2), ("Brazil", 3)];

    /* 1st method of conversion */
    let mut teams_map1 = HashMap::new();
    for team in &teams {
        teams_map1.insert(team.0, team.1);
    }

    /* 2nd */
    let mut teams_map2 = HashMap::from(teams);

    /* 3rd */
    let mut teams_map3: HashMap<&str, i32> = teams.into_iter().collect();
    /* here you have to explicitly annotate */

    let x = teams_map1.entry("Netherland").or_insert(7);
    /* means return the value of the key "Netherland", if this key doesn't
    exist, put it and assign it the value of 7 */
    println!("teams_map1 = {:#?}", teams_map1);

    let x = teams_map1.entry("Germany").or_insert_with(what_rank_is_ger);
    /* insert_with executes the function given (no parenthesis like the one you are
    reading from now) and assign the valuse it returns to the key IF IT DOESN't exist  */

    let x = teams_map1
        .entry("Netherland")
        .or_insert_with(what_rank_is_ger);
    /* will not get executed */

    println!("teams_map1 = {:#?}", teams_map1);
    let germ: &mut i32 = teams_map1.entry("Germany").or_insert_with(what_rank_is_ger);
    *germ += 1;
    println!("teams_map1[Germany] = {}", teams_map1["Germany"]);

    /* f32 and f64 doesn't implment hash so they can't be used in hashmap as keys */
    /* a custom key (struct or enum) can be used in the hasmap */
    #[derive(Debug, Eq, PartialEq, Hash)]
    struct Man {
        name: String,
        age: i32,
    }
    let people0 = [
        (
            Man {
                name: "Thoman".to_string(),
                age: 21,
            },
            67,
        ),
        (
            Man {
                name: "Muhammad".to_string(),
                age: 29,
            },
            87,
        ),
        (
            Man {
                name: "Doe".to_string(),
                age: 0,
            },
            100,
        ),
    ];
    let hps = HashMap::from(people0);

    /* can initialize initial capacity */
    let mut hm1: HashMap<u8, u128> = HashMap::with_capacity(1000);
    println!("hm1.capacity() = {}", hm1.capacity());
    /* will initialize with capacity equal OR MORE THAN the specified.
    (1000 in our example) */

    /* can shrink as well */
    hm1.shrink_to(50);
    println!("hm1.capacity() = {}", hm1.capacity());

    /* can shrink to fit as well */
    hm1.shrink_to_fit();
    println!("hm1.capacity() = {}", hm1.capacity());


}

fn what_rank_is_ger() -> i32 {
    11
}
