fn main() {

let k: u32="42".parse().expect("not an integer!");
println!("{k}");

let tup: (i32, f64, u8) = (500, 6.4, 1); //optional type annotations

//to access individual values inside a tuple 
let (x,y,z) = tup; //destructuring

println!("The values are: {x},{y},{z}");
let _five_hundred = tup.0;

let _six_point_four = tup.1;

let _one = tup.2;

let a: [i32; 5] = [1, 2, 3, 4, 5]; //array declaration

let _b=[3;5]; //5 elements with each value 3

let _first = a[0];
let _second = a[1];

}
