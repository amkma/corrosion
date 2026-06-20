use std::collections::HashMap;

fn main() {
    /* Iterator allows to perform task on sequence of items in turn.
    Iterators are lazy. meaning no effect until methods are called that
    consume the iterator to use it up.
    all traitors implement trait iterator which has next method, which
    get calls automatically when traversing over some data.
    some methods consume iterator while others produce new one
    from the provied one. */

    /* for loop */
    let v0 = vec![1, 5, 2];
    for x in v0.iter() {
        /* iter so i am able to use it again */
        print!("{}\t", x);
    }
    println!();

    for x in v0.clone().into_iter() {
        /* same as above,
        compiler implicitly does that btw */
        print!("{}\t", x);
    }
    println!();

    let mut v1 = vec![5, 6, 8].into_iter();
    /* have to make it mutable because next takes mutable reference */
    println!("v1.next(): {:?}", v1.next()); /* Option type, meaning Some() and None */
    println!("v1.next(): {:?}", v1.next());
    println!("v1.next(): {:?}", v1.next());

    /*
    into_iter(): consumes the collection, the collection is no more usable
    iter(): borrows each element in the collection through each iteration,
    the collection is reusable
    into_mut(): borrows each element in the collection mutably, the element
    is thus modifiable.
    */
    let mut names1 = vec!["Asaad", "Bassiouni", "Kulaib"];
    for name in names1.iter_mut() {
        *name = match name {
            &mut "Kulaib" => "Hala hala hala, kulaib",
            _ => *name,
        }
    }
    println!("names1 = {:?}", names1);

    /* using iter_mut outside for loop */
    let mut v3 = vec![4, 5, 6];
    let mut vi3 = v3.iter_mut();

    /* modify first item */
    if let Some(x) = vi3.next() {
        *x = 7
    }
    println!("v3 = {:?}", v3);

    /* Custom Iterator on struct */
    struct Counbter {
        count: u64,
    }

    impl Counbter {
        /* just an associatyed function that creates new Instance */
        fn new() -> Counbter {
            Counbter { count: 0 }
        }
    }
    impl Iterator for Counbter {
        /* specify item return type */
        type Item = u64;
        fn next(&mut self) -> Option<Self::Item> {
            if self.count < 6 {
                /* increment */
                self.count += 1;
                /* return */
                Some(self.count)
            } else {
                /*return if 6 or more */
                None
            }
        }
    }
    let mut count0 = Counbter::new();
    for _ in 0..10 {
        println!("count0.next() = {:?}", count0.next());
    }

    /* Fibonacci Example */
    #[derive(Debug)]
    struct Fibo {
        curr: u128,
        next: u128,
    }
    impl Fibo {
        fn new() -> Fibo {
            Fibo { curr: 0, next: 1 }
        }
    }
    impl Iterator for Fibo {
        type Item = u128;
        fn next(&mut self) -> Option<Self::Item> {
            let forward = self.next + self.curr;
            self.curr = self.next;
            self.next = forward;
            Some(self.curr)
        }
    }
    let mut fib0 = Fibo::new();
    for _ in 0..13 {
        println!("fib0.next() = {:?}", fib0.next());
    }

    /* summing values */
    let mut v4 = vec![5,6,7];
    let v4iter = v4.iter();
    let v4sum:i32 = v4iter.sum();
    println!("v4sum = {}",v4sum);
    /* sum now owns v4iter so can't use v4 anymore */
    println!("v4 = {:?}",v4);
    // println!("v4iter = {:?}",v4iter); /* no, error */

    /* collect takes from iter the values and make collection */
    let names1 = [("maggy",35),("kingstan",16)];
    let nameshashed1:HashMap<&str,i32> = names1.into_iter().collect();
    /* must be explicitly annotated */

    let v5:Vec<&i32> = v4.iter().collect();
    println!("v5 = {:?}",v5);

    /* Iterator adaptors */
    let v6: Vec<_>= v4.iter().map(|x| x + 1).collect();
    println!("v6 = {:?}",v6);
}
