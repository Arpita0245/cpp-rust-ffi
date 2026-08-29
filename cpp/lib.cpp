#include <cstring>
#include <string>
#include <algorithm>
#include <cctype>

extern "C" {

    // Calculate the length of a C-style string
    int str_length(const char* input) {
        if (input == nullptr) {
            return 0;
        }

        return static_cast<int>(std::strlen(input));
    }

    // Reverse a string and return a newly allocated C string
    char* str_reverse(const char* input) {
        if (input == nullptr) {
            return nullptr;
        }

        std::string result(input);
        std::reverse(result.begin(), result.end());

        char* output = new char[result.length() + 1];
        std::strcpy(output, result.c_str());

        return output;
    }

    // Count vowels in a string
    int count_vowels(const char* input) {
        if (input == nullptr) {
            return 0;
        }

        int count = 0;

        for (size_t i = 0; input[i] != '\0'; ++i) {
            char c = static_cast<char>(
                std::tolower(static_cast<unsigned char>(input[i]))
            );

            if (c == 'a' || c == 'e' || c == 'i' ||
                c == 'o' || c == 'u') {
                count++;
            }
        }

        return count;
    }

    // Convert a string to uppercase and return a newly allocated C string
    char* to_uppercase(const char* input) {
        if (input == nullptr) {
            return nullptr;
        }

        std::string result(input);

        for (char& c : result) {
            c = static_cast<char>(
                std::toupper(static_cast<unsigned char>(c))
            );
        }

        char* output = new char[result.length() + 1];
        std::strcpy(output, result.c_str());

        return output;
    }

    // Free memory allocated by str_reverse() and to_uppercase()
    void free_string(char* input) {
        delete[] input;
    }
}