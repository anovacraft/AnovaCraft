// The C interface of AnovaCraft (crates/app-intents) linked from
// libapp_intents.a: the application itself, and its agent tools
// (crates/app-agent/src/ffi.rs). Every string the agent functions return is
// JSON and must be released with anovacraft_agent_free exactly once.
#ifndef ANOVACRAFT_AGENT_H
#define ANOVACRAFT_AGENT_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Run AnovaCraft (the window, or a command-line job named by the program's
/// arguments); returns the exit status. Called once, by main.swift.
int anovacraft_main(void);
/// Run tool `tool` with JSON arguments `args`: {"ok", "text", "data", "images"} or {"ok": false, "error"}.
char *anovacraft_agent_call(const char *tool, const char *args);
/// Open the data or project file at `path`: {"ok", "tables"} with the new table ids.
char *anovacraft_agent_open(const char *path);
/// Set the folders exports may be written to (a JSON list of paths).
void anovacraft_agent_set_folders(const char *folders);
/// Run an iPhone app command (crates/app-agent/src/phone.rs) with JSON `args`:
/// {"ok": true, …} or {"ok": false, "error"}.
char *anovacraft_phone_call(const char *command, const char *args);
/// Bytes built into the app; `data` is static (never freed), null when there is none.
typedef struct {
    const unsigned char *data;
    size_t len;
} AnovacraftBytes;
/// A document the app carries: 0 Quick Guide, 1 Reference Manual, 2 Validation
/// Study (PDFs), 3 the open-source licence notices (UTF-8 text), 4 the iPhone
/// Quick Guide, 5 the iPhone Reference Manual (PDFs).
AnovacraftBytes anovacraft_bundled_document(unsigned int which);
/// Release a string returned by the functions above.
void anovacraft_agent_free(char *text);

#ifdef __cplusplus
}
#endif

#endif
