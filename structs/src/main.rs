struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active : true,
        username,
        email,
        sign_in_count: 1,

    }
}

fn main() {

    let mut user1 = build_user(String::from("email"), String::from("test"));
    user1.email = String::from("test");

    let user2 = User{
        email: String::from("email2"),
        ..user1
    };
    std::println!("user1{}", user2.username);

}
