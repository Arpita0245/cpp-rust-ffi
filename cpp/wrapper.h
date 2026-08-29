#ifndef WRAPPER_H
#define WRAPPER_H

#ifdef __cplusplus
extern "C" {
#endif

int str_length(const char* input);

char* str_reverse(const char* input);

int count_vowels(const char* input);

char* to_uppercase(const char* input);

void free_string(char* input);

#ifdef __cplusplus
}
#endif

#endif