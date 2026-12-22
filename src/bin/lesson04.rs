fn main() {
    let mut number = 3;

    for i in 1..=4 {
        println!("1number: {}",i);
    }

    println!("=============");
     for i in (1..=4).rev() {
        println!("2number: {}",i);
    }

     println!("=============");
     for i in (1..=10).rev().step_by(2) {
        println!("2number: {}",i);
    }

    println!("=============");
    while number >0 {
        println!("result: {}",number);
        number -=1;
    }
    let mut count = 0;
    println!("=============");
    loop {
        count += 1;
        println!("Count : {}",count);

        if count == 5 {
            break;
        }
    }
    let array= [10,20,30,40,50];
    println!("=============");
    for el in array {
        println!("Array El: {}",el);
    }
}