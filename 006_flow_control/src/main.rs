use rand::Rng;
fn main() {
    /* regular flow is top bottom line by line */
    let num0 = rand::rng().random_range(-10..=10);

    println!("num0 is {num0}");
    if num0 > 0 {
        println!("num0 is positive")
    } else if num0 < 0 {
        println!("num0 is negative")
    } else {
        println!("num0 is zero")
    }

    /* "if" can be used in assignments as well */
    let num1 = if num0 > 0 && num0 < 5 {
        println!("num0 is small positive, num1 must be big positive");
        /* making no sense but go with me */
        rand::rng().random_range(10..50)
    } else if num0 < 0 && num0 > -5 {
        println!("num0 is small negative, num1 must be big negative");
        rand::rng().random_range(-50..-10)
    } else {
        0
    };
    println!("num1 = {num1}");

    for i in -num0..=num0 {
        println!("i loop {i} times."); /* still no sense at all... */
    }

    let colors = [
        String::from("Grown"),
        "Glue".to_string(),
        String::from("Red"),
    ];

    for color in &colors {
        /* without '&' the ownership will move to the
        for loop and we would not be able to use "colors" again */
        println!("{color}");
    }
    println!("{:?}", colors);

    /* enumerate */
    for (index, value) in colors.iter().enumerate()
    /* iter to convert it to iterator then enumerate */
    {
        println!("In position {} we have {}", index + 1, value)
    }

    /* while */
    let mut i0: u8 = 0;
    while i0 < 10 {
        if i0 % 15 == 0 {
            println!("fizzbuzz")
        } else if i0 % 5 == 0 {
            println!("fizz")
        } else if i0 % 3 == 0 {
            println!("buzz")
        } else {
            println!("{}", i0)
        }
        i0 += 1;
    }

    /* break statement */
    let mut n0 = 0;
    for i1 in 0..=100 {
        if i1 == 67 {
            /* break when reaching 67 */
            break;
        }
        n0 += 1;
    }
    println!("n0 = {n0}");

    for i in 0..=5 {
        if i == 3 {
            continue;
        }
        println!("i am {i}")
    }

    /* "loop" keyword is executes the block infinitely (like while true)
    can be escaped by break */
    let mut count0 = 0;
    loop {
        if count0 == 3 {
            println!("lucky number :) => {count0}");
            count0 += 1;
            continue;
        }
        println!("{count0}");

        if count0 == 9 {
            println!("fine thats enough");
            break;
        }
        count0 += 1;
    }

    /* can even manipulate value before breaking */
    let mut count1 = 0;
    count1 = loop {
        println!("count1 = {count1}");

        if count1 == 6 {
            break count1 * 7;
        }
        count1 += 1;
    };
    println!("count1 = {count1}");

    /* Loops with names */
    let mut count2 = 0;
    'outeran: loop {
        'inneran_01: loop{
            count2+=1;
            if count2 >= 10{
                break 'inneran_01;/* get out of the inner loop */
            }
        }
        count2+=5;
        '_inneran_02: loop{
            if count2 >= 30{
                break 'outeran;
            }
            continue 'outeran;/* start the outer loop over again */
        }
    }
    println!("count2 = {count2}");

    
}
