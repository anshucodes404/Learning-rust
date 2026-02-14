struct Color(u8, u8, u8);
struct Point(u8, u8, u8);

fn main() {
    println!("Hello, world!");
    let color = Color(34, 56, 23);
    let point = Point(23, 45, 23);

    move_color(color);
    // move_color(point); // not compile as it want Color as the data type

    move_point(point);
    // move_point(color);
}

fn move_color(color: Color){
    println!("The color is {}, {}, {} ", color.0, color.1, color.2);
}

fn move_point(point: Point){
    println!("The color is {}, {}, {} ", point.0, point.1, point.2);
}