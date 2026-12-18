// fn main() {
/* comment*/
//     let mut num = 50;
//     println!("Result: {}",num);
//     num = 45;
//     println!("Result: {}",num);
//     let num: f32 = 5.555;
//     println!("Result: {}",num);
//     let num: f64 = 5.666666;
//     println!("Result: {}",num);
//     let sym: char = '#';
//     println!("Result: {}",sym);
//     let is_has_car : bool = false;
//     println!("Result: {}",is_has_car);

//const
//   const USER_MAX : u32 = 1_000_000;
//     println!("info: {}",USER_MAX);
// //tuple
//     let mut user_alex: (i8,bool,f32,char) = (42,true,1.86,'R');
//     user_alex.2 = 2.0;
//     println!("info: {}",user_alex.2);
//array
// let arr:[i32;5] = [1,2,3,4,5];
// let arry = [1,2,3,4,5];

// }
use std::io;

fn main() {
    //User input
    let mut num1 = String::new();
    let mut num2 = String::new();

    println!("Enter num1:");
    io::stdin()
        .read_line(&mut num1)
        .expect("Fail to read information");

    println!("Enter num2:");
    io::stdin()
        .read_line(&mut num2)
        .expect("Fail to read information");

    let data1: i16 = num1.trim().parse().expect("Please enter valid number");
    let data2: u8 = num2.trim().parse().expect("Please enter valid number");

    println!("Result 1: {} \n Result 2: {}", data1, data2);

    let res: i16 = data1 + data2 as i16;
    println!("Result: {}", res);
}
