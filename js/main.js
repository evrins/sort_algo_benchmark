// Helper function to swap two elements in an array
const swap = (arr, i, j) => {
  [arr[i], arr[j]] = [arr[j], arr[i]]; // ES6 array destructuring for swapping
};

// Function to partition the array around a pivot
const partition = (arr, low, high) => {
  // Choose the last element as the pivot
  const pivot = arr[high];
  // Index of the smaller element (tracks the correct position for the pivot)
  let i = (low - 1);

  for (let j = low; j < high; j++) {
    // If the current element is smaller than or equal to the pivot
    if (arr[j] <= pivot) {
      i++;
      swap(arr, i, j);
    }
  }

  // Swap the pivot element with the element at the correct pivot position (i + 1)
  swap(arr, i + 1, high);
  // Return the partition point
  return i + 1;
};

// Main quick sort function
const quickSortInPlace = (arr, low = 0, high = arr.length - 1) => {
  // Base case: only sort if the sub-array has more than one element
  if (low < high) {
    // pivotIndex is the partitioning point, arr[pivotIndex] is now at the right place
    const pivotIndex = partition(arr, low, high);

    // Recursively sort the elements before pivot and after pivot
    quickSortInPlace(arr, low, pivotIndex - 1);
    quickSortInPlace(arr, pivotIndex + 1, high);
  }
  return arr;
};

const args = process.argv.slice(2);

const loops = parseInt(args[0], 10);

startTime = performance.now();

let targetArray = [];
for (let i = 0; i < loops; i++) {
    targetArray = [64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42];
    quickSortInPlace(targetArray);
}

endTime = performance.now();

duration = (endTime - startTime) * 1_000

console.log(`loops: ${loops}, cost: ${duration} us, arg: ${(duration / loops)} us`)


console.log(`array after sort: ${targetArray}`);
