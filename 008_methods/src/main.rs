use crate::TrafficLightColor::{Green, Yellow};

#[derive(Debug)]
struct Rectangle {
    width: u16,
    height: u16,
    center: (i16, i16),
}

impl Rectangle {
    /* method: a function assosiated with a struct or enum */
    // fn area(self) -> u32 { /* not recommended as it will be borrowed */
    fn area(&self) -> u32 {
        self.width as u32 * self.height as u32
    }

    // fn perimeter(self:&Self){
    fn perimeter(&self) -> u32 {
        /* sugar syntax for the line above*/
        2 * self.height as u32 + 2 * self.width as u32
    }

    /* Passing as mutable */
    fn change_center(&mut self, x: i16, y: i16) {
        self.center = (x, y)
    }
}

/* can have more than impl block for one struct or enum or etc. */
impl Rectangle {
    /* Associated function: a function that associated with a struct or enum
    but doesn't take self as the first parameter */
    fn new(width: u16, height: u16, center: (i16, i16)) -> Self /* or Recatngle */ {
        Rectangle /* or Self */{
            width: width,
            height, /* sugar syntax for what above */
            center,
        }
    }
}

#[derive(Debug)]
enum TrafficLightColor{
    Yellow,
    Red,
    Green
}

impl TrafficLightColor{
    fn get_color(&self)->&str{
        match self{
            TrafficLightColor::Yellow =>"yellow",
            Self::Red=>"red",
            Self::Green =>"green"
        }
    }
}

fn main() {
    /**************************struct******************************/
    let rec0 = Rectangle {
        width: 5,
        height: 3,
        center: (5, 4),
    };
    println!("area of rec0: {}", &rec0.area());
    println!("perimeter of rec0: {}", rec0.perimeter());

    let mut rec1 = Rectangle::new(13, 20, (-20, 11));
    println!("rec1 = {:#?}", rec1);

    println!("rec1 center: {:?}", rec1.center);
    rec1.change_center(-13, 14);
    println!("rec1 center: {:?}", rec1.center);

    /**************************enum********************************/
    let c:TrafficLightColor = TrafficLightColor::Yellow;
    assert_eq!(c.get_color(),"yellow");
    println!("c = {:?}",c);
}
