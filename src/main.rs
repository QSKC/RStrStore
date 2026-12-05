#[derive(Debug)]
struct SvStore {
    data: Vec<String>,
    next_id: u32,
}
impl SvStore {
    fn make() -> Self {
        Self {
            data: Vec::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, text: String) -> u32 {
        let id = self.next_id;
        self.data.push(text);
        self.next_id = id + 1;
        id
    }
    fn list(&self) {
        if self.data.is_empty() {
            println!("(aint nothin to show)");
        }
        for string in &self.data {
            println!("-{}", string);
        }
    }
    // fn remove() ->
}
fn main() {
    let what_the_fuck = "string valhalla";
    println!("Hello, world!");
    println!("{}", what_the_fuck);

    let mut str_store = SvStore::make();
    str_store.add(String::from(
        "character array, building character since the 70's",
    ));

    str_store.add(String::from("\n\'we gotta lay it down hard\'"));
    str_store.add(String::from("\'sexy bus driver\'"));
    str_store.add(String::from("\'welcome to delta green motherfucker\'"));
    str_store.add(String::from(
        "Yea, i was listening to delta pink while writing this, at around 4:15 in the morning",
    ));
    str_store.list();

    let index = 3;
    let get_item_at_index = str_store.data.get(index);
    println!("get_item_at_index({}): {:?}", index, get_item_at_index);

    // let v: i32 = Vec::new();
    let v = vec![1, 2, 3];
    let third: &i32 = &v[2];
    println!("third element of vector v (index_item_at_position_3): {third}");
    // this will panic: let hundredth = &v[100];
    // but using get method, you have control over what happens when trying to reach an index out of bounds
    println!("and now for the get method and pattern matching the Option result");
    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("the third element is: {third}"),
        None => println!("there is no third element!"),
    }
}
