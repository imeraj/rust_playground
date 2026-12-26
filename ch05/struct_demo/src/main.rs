#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

struct AlwaysEqual;

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let mut user = build_user(
        String::from("meraj.enigma@gmail.com"),
        String::from("meraj"),
    );
    user.email = String::from("anotheremail@example.com");
    println!("User: {user:?}");
    println!("User.email: {}", user.email);

    let user1 = User {
        email: String::from("porshia.oishi@gmail.com"),
        ..user
    };
    println!("User1: {user1:?}");
    println!("User.email: {}", user1.email);

    let black = Color(1, 2, 3);
    let _origin = Point(0, 0, 0);
    println!("Last value: {}", black.2);

    let subject = AlwaysEqual;

    let rect = Rectangle {
        width: 20,
        height: 30,
    };
    println!("The read of the rect: {}", rect.area());

    let square = Rectangle::square(3);
    println!("The square looks like: {square:?}")
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
