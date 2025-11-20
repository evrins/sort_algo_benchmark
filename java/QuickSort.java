import java.time.Duration;
import java.time.Instant;
import java.util.Arrays;

public class QuickSort {

    public static void main(String[] args) {

        long loops = Long.parseLong(args[0]);
        int[] arr = {};

        Instant startTime = Instant.now();
        for (int i = 0; i < loops; i++) {
            arr = new int[]{64, 34, 25, 12, 22, 11, 90, 88, 76, 50, 42};
            quickSort(arr, 0, arr.length - 1);
        }

        Instant endTime = Instant.now();

        double duration = (double)Duration.between(startTime, endTime).toNanos() / 1000.0;
        System.out.printf("counts: %d, cost: %f us, arg: %.4f us\n", loops, duration, duration / (double) loops);
        System.out.printf("array after sort: %s\n", Arrays.toString(arr));
    }

    public static void quickSort(int[] arr, int low, int high) {
        if (low < high) {
            int pi = partition(arr, low, high);
            quickSort(arr, low, pi - 1);
            quickSort(arr, pi + 1, high);
        }
    }

    public static int partition(int[] arr, int low, int high) {
        int pivot = arr[high];
        int i = (low - 1);
        for (int j = low; j < high; j++) {
            if (arr[j] <= pivot) {
                i++;
                int temp = arr[i];
                arr[i] = arr[j];
                arr[j] = temp;
            }
        }
        int temp = arr[i + 1];
        arr[i + 1] = arr[high];
        arr[high] = temp;
        return i + 1;
    }
}
