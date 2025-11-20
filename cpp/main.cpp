#include <iostream>
#include <vector>
#include <chrono>
#include <iomanip>

void swap(int& a, int& b) {
    int temp = a;
    a = b;
    b = temp;
}

int partition(std::vector<int>& arr, int low, int high) {
    int pivot = arr[high];
    int i = low - 1;
    
    for (int j = low; j < high; j++) {
        if (arr[j] <= pivot) {
            i++;
            swap(arr[i], arr[j]);
        }
    }
    
    swap(arr[i + 1], arr[high]);
    return i + 1;
}

void quicksort(std::vector<int>& arr, int low, int high) {
    if (low < high) {
        int pi = partition(arr, low, high);
        quicksort(arr, low, pi - 1);
        quicksort(arr, pi + 1, high);
    }
}

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::cerr << "Usage: " << argv[0] << " <loops>" << std::endl;
        return 1;
    }
    
    int loops = std::atoi(argv[1]);
    
    auto startTime = std::chrono::high_resolution_clock::now();
    
    std::vector<int> data;
    for (int i = 0; i < loops; i++) {
        data = {64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42};
        quicksort(data, 0, data.size() - 1);
    }
    
    auto endTime = std::chrono::high_resolution_clock::now();
    
    auto duration = std::chrono::duration_cast<std::chrono::microseconds>(endTime - startTime).count();
    
    std::cout << "counts: " << loops << ", cost: " << duration << " us, arg: " 
              << std::fixed << std::setprecision(4) << (double)duration / loops << " us" << std::endl;
    
    std::cout << "array after sort: ";
    for (int num : data) {
        std::cout << num << " ";
    }
    std::cout << std::endl;
    
    return 0;
}
