fn main() {
    print_labeled_measurement(5, 'h');

    let y = {
        let x = 3;
        x + 1 //no semicolon cause it's just an expression
    };//if you add semicolon it doesnt return a value to y cause then it becomes a statement

    println!("The value of y is: {y}");

}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}
//rust doesnt care where you defined your functions as long as they are defined with in the scope.