fn main() {
    //array
    // let arr1:[u8; 5] = [1, 2, 3, 4, 5]; decleration of array
    // let mut arr1;
    // arr1=[1,2,3,4,5];
    // println!("arr1: {:?}", arr1);
    // println!("arr1[0]: {}", arr1[0]);

    let mut arr:[&str; 5] = ["one", "two", "three", "four", "five"];
    write_array(&mut arr);
    println!("arr= {:?}", arr);
}
// fn write_array(mut arr1: [&str; 5]) {// aar1 new copy of arr is created and passed to the function
//     arr1[0] = "zero";
//     println!("arr={:?}", arr1);
// }

fn write_array(arr2: &mut [&str; 5]) {
    arr2[0] = "zero";
    println!("arr={:?}", arr2);
}