import time
import sys


def quicksort(arr, low, high):
    if low < high:
        pi = partition(arr, low, high)
        quicksort(arr, low, pi - 1)
        quicksort(arr, pi + 1, high)


def partition(arr, low, high):
    pivot = arr[high]
    i = low - 1
    for j in range(low, high):
        if arr[j] <= pivot:
            i += 1
            arr[i], arr[j] = arr[j], arr[i]
    arr[i + 1], arr[high] = arr[high], arr[i + 1]
    return i + 1


if __name__ == "__main__":
    loops = int(sys.argv[1])

    start_time = time.perf_counter()

    for _ in range(loops):
        data = [64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42]
        quicksort(data, 0, len(data) - 1)

    end_time = time.perf_counter()

    duration = (end_time - start_time) * 1_000_000  # Convert to microseconds
    print(f"loops: {loops}, cost: {duration} us, arg: {(float(duration) / float(loops)):.4f} us")

    print("排序后的数组:", data)
