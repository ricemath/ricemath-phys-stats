/* Test glue: reads a decimal number from fixed-width COBOL text, exactly as strtod does.
 * The tests use it because the fixture rows hold numbers as text. */
#include <stdlib.h>
#include <string.h>

int rmcob_parse(const char *text, int width, double *out);
int rmcob_parse(const char *text, int width, double *out) {
    char buffer[128];
    char *end = 0;
    int length = width;
    while (length > 0 && (text[length - 1] == ' ' || text[length - 1] == '\0')) {
        length--;
    }
    if (length <= 0 || length >= (int)sizeof buffer) {
        return 1;
    }
    memcpy(buffer, text, (size_t)length);
    buffer[length] = '\0';
    *out = strtod(buffer, &end);
    return *end == '\0' ? 0 : 1;
}
