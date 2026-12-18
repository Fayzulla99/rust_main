fn main() {
    //const
    const USER_MAX: u32 = 1_000_000;
    println!("info: {}", USER_MAX);
    //tuple
    let mut user_alex: (i8, bool, f32, char) = (42, true, 1.86, 'R');
    user_alex.2 = 2.0;
    println!("info: {}", user_alex.2);
    //array
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("info: {}", arr[0]);
    let arr2 = [1, 2, 3, 4, 5];
    println!("info: {}", arr2[2]);
}
