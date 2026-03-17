#[derive(Debug)]
struct Rectangel {
    width: u32,
    height: u32,
}

impl Rectangel {
   fn area(&self) -> u32 {
    return self.width * self.height;
} 
}

fn main() {
    let rec = Rectangel{
        width: 32,
        height: 21,
    };

    println!("The area is {}.", rec.area());
    println!("The rectangle is {rec:#?}");
}

