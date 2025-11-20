use std::{env, vec};
use std::time::SystemTime;

fn main() {
    let args: Vec<String> = env::args().collect();
    let loops = args[1].parse::<i64>().unwrap();

    let start_time = SystemTime::now();

    let mut data: Vec<i32> = vec![];
    for _ in 0..loops {
        data = vec![64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42];
        quick_sort(&mut data);
    }

    let end_time = SystemTime::now();
    let duration = end_time.duration_since(start_time).unwrap();
    println!(
        "loops: {:?}, cost: {:?}, avg: {:?} us",
        loops,
        duration,
        duration.as_micros() as f64 / loops as f64
    );

    println!("Sorted array: {:?}", data);
}

// The main entry function for quicksort, which handles the initial call with the full slice
pub fn quick_sort(arr: &mut [i32]) {
    // The actual recursive function needs to handle array boundaries
    // We cast the length to isize to safely handle potential negative indices during recursion
    quick_sort_recursive(arr, 0, (arr.len() - 1) as isize);
}

// The recursive quicksort function using isize for index safety
fn quick_sort_recursive(arr: &mut [i32], low: isize, high: isize) {
    if low < high {
        // pi is the partitioning index, arr[pi] is now at the right place
        let pi = partition(arr, low, high);

        // Recursively sort elements before partition and after partition
        quick_sort_recursive(arr, low, pi - 1);
        quick_sort_recursive(arr, pi + 1, high);
    }
}

// This function takes the last element as the pivot, places the pivot element at its correct position
// in the sorted array, and places all smaller elements to the left of the pivot and all greater
// elements to the right of the pivot
fn partition(arr: &mut [i32], low: isize, high: isize) -> isize {
    let pivot = arr[high as usize];
    // Index of the smaller element and indicates the right position of the pivot found so far
    let mut i = low - 1;

    for j in low..high {
        // If current element is smaller than or equal to pivot
        if arr[j as usize] <= pivot {
            i += 1;
            // swap arr[i] and arr[j]
            arr.swap(i as usize, j as usize);
        }
    }

    // swap arr[i+1] and arr[high] (or pivot)
    arr.swap((i + 1) as usize, high as usize);

    i + 1
}
