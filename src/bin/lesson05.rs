macro_rules! prln {
    ($msg:expr)=>{
        println!("{}",$msg);
    };
}
//modul
mod math {
    pub fn add (a:i32, b:i32)-> i32{
        a+b
    }
    pub fn minus (a:i32,b:i32)-> i32{
      a-b
    }
}

fn main() {
    let tuple = (8,8);
    let mut user = String :: from("Alex");

    println!("Result add : {}",math::add(5,5));
    println!("Result minus : {}",math::minus(24,5));
    println!("User name :{}",user);

    // println!("{}",user_change(&mut user));
    user_change(&mut user);

    println!("User name2 :{}",user);
   println!("Tuple fn : {}",mult(&tuple));


   //macros
   prln!("hello , macro");
}
 //oddiy funktsiya yaratish 


//sting bilan ishlash
fn user_change (data : &mut String){
    println!("fn: {} ",data);
     *data = String::from("BoB");
}
//kortejlar bilan ishlash
fn mult (tupl : &(i32 ,i32))-> i32{
    tupl.0 * tupl.1 
    //oxirida ; belgisi qoyilmaganiga avto return boldi 
}
