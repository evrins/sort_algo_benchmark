loops = 1000000

.PHONY: bench-rust bench-go bench-py bench-js bench-java bench-cpp

bench-rust:
	cd rust && cargo run -r ${loops}

bench-go:
	cd go && go run main.go ${loops}

bench-py:
	cd py && uv run main.py ${loops}

bench-js:
	cd js && node main.js ${loops}

bench-java:
	cd java && java QuickSort.java ${loops}

bench-cpp:
	cd cpp && g++ -std=c++17 -O2 -Wall -o cpp_out main.cpp && ./cpp_out ${loops}

bench-all: bench-rust bench-go bench-py bench-js bench-java bench-cpp
