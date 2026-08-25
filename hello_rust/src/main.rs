fn main() {
    println!("Hello, world!");
    let mut nums:u8 = 5;
    println!("Nums is : {}",nums);
    nums = 198;
    println!("Nums is : {}",nums);
    let mut name:String = String::from("Arafat");
    println!("Name is : {}",name);
    name.push_str(" Rahman");
    println!("{}",name);
    let emp:(u8,&str)=(32,"kaku");
    let (emp_age,emp_name) = emp;
    println!("{}{}",emp_age,emp_name);
}
  