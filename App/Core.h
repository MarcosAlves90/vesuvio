#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef void Clara;
Clara *cc_new(void);
void cc_free(Clara *);
bool cc_push(Clara *, uint8_t, const uint8_t *, size_t);
size_t cc_count(const Clara *);
const uint8_t *cc_get(const Clara *, size_t, uint8_t *, size_t *, uint64_t *);
int32_t cc_file(Clara *, const uint8_t *, size_t, bool);
void cc_clear(Clara *);
