#include <stdio.h>
#include <string.h>
#include "../bat.h"

int main(void)
{
    const char *text = "<span style=\"color: #ff00cc\">Hello world!</span>\n";
    const char *language = "html";
    const char *theme = "Nord";

    BatPrintOptions options = {
        .tab_width = 4,
        .colored_output = 1,
        .true_color = 1,
        .header = 1,
        .line_numbers = 1,
        .grid = 1,
        .rule = 1,
        .show_nonprintable = 0,
        .snip = 1,
        .wrapping_mode = 1,
        .use_italics = 1,
        .paging_mode = 0,
        .highlight_line = 0};

    if (bat_pretty_print(text, strlen(text), BatBytes, language, theme, options) != 0)
        return 1;

    if (bat_pretty_print("test_input.html", 0, BatFile, language, theme, options) != 0)
        return 1;

    const char *file_paths[] = {"test_input1.html", "test_input2.html"};
    if (bat_pretty_print((const char *)file_paths, 2, BatFiles, language, theme, options) != 0)
        return 1;

    const char *output = NULL;
    size_t output_length = 0;
    BatPrintOptions plain = {0};
    if (bat_pretty_print_to_string(text, strlen(text), BatBytes, language, theme,
                                  plain, &output, &output_length) != 0)
        return 1;

    int matches = output && output_length == strlen(text) && strcmp(output, text) == 0;
    bat_free_string(output);
    if (!matches)
    {
        fputs("Unexpected bat_pretty_print_to_string output\n", stderr);
        return 1;
    }

    return 0;
}
