CXX = g++
CXXFLAGS = -std=c++17 -O2 -Wall
TARGET = sort_algo_benchmark

all: $(TARGET)

$(TARGET): main.cpp
	$(CXX) $(CXXFLAGS) -o $(TARGET) main.cpp

clean:
	rm -f $(TARGET)

run: $(TARGET)
	./$(TARGET) 100000

.PHONY: all clean run
