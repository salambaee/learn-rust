fn main() {
    let a = [1, 2, 3, 4, 5];
    println!("{:?}", a);
    
    let months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    println!("{:?}", months);

    // also write an array's type like so
    let b: [i32; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", b);

    // writing an array's to contain the same value
    let c = [3; 5]; // [3, 3, 3, 3, 3]
    println!("{:?}", c);

    let first = a[0];
    let second = b[1];
    println!("{first}, {second}");
}
