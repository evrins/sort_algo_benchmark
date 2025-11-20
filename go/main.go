package main

import (
	"fmt"
	"os"
	"strconv"
	"time"
)

func quicksort(arr []int, low, high int) {
	if low < high {
		pi := partition(arr, low, high)
		quicksort(arr, low, pi-1)
		quicksort(arr, pi+1, high)
	}
}

func partition(arr []int, low, high int) int {
	pivot := arr[high]
	i := low - 1
	for j := low; j < high; j++ {
		if arr[j] <= pivot {
			i++
			arr[i], arr[j] = arr[j], arr[i]
		}
	}

	arr[i+1], arr[high] = arr[high], arr[i+1]
	return i + 1
}

func main() {
	loops, err := strconv.Atoi(os.Args[1])
	if err != nil {
		panic(err)
	}

	startTime := time.Now()

	var data []int
	for range loops {
		data = []int{64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42}
		quicksort(data, 0, len(data)-1)
	}

	endTime := time.Now()

	duration := endTime.Sub(startTime).Microseconds()
	fmt.Printf("counts: %d, cost: %d us, arg: %.4f us\n", loops, duration, float64(duration)/float64(loops))
	fmt.Println("array after sort:", data)
}
