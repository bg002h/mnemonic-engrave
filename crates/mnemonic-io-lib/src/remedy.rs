//! The text that tells a person how to take a command, with a secret in it, out of the shell
//! history.
//!
//! **No printed step rewrites, copies, filters or clears a history.** The scripts that did were
//! faulty in every review: they lost commands that held no secret, or left the secret without a
//! word. A person takes the line out in an editor. fish edits its own history, and asks the person
//! which entries to delete.
//!
//! Three things the steps rest on:
//!
//! - A shell writes what it holds in memory when it closes, so every terminal is closed first.
//! - `unset HISTFILE` keeps the one terminal that runs the editor from writing its memory over the
//!   edited file when it closes.
//! - The person searches for the command and never types the secret, which would record it again.

/// The form in which a caller's own pattern writes the space between its words
/// (mnemonic-toolkit). The text shows it as the space.
const CALLERS_BETWEEN: &str = "[^[:alnum:]_./-][^[:alnum:]_./-]*";

/// The block as it is printed, indented to sit inside a refusal: the first line has no
/// indentation of its own, the others six spaces.
///
/// `command` is the words of the command (`me sysw pack`). A caller that hands over a pattern
/// with [`CALLERS_BETWEEN`] between its words is shown with spaces there.
pub fn history_purge_block(command: &str) -> String {
    let shown = command.replace(CALLERS_BETWEEN, " ");
    [
        "YOUR SHELL MAY KEEP THIS COMMAND, WITH THE SECRET, IN ITS HISTORY. To take it out:".to_string(),
        "  1. Close every open terminal. A shell can write its history when it closes.".to_string(),
        "  2. Open one new terminal and type the line for your shell:".to_string(),
        "       bash or zsh:  f=$HISTFILE; unset HISTFILE; nano \"$f\"".to_string(),
        format!("       fish:         history delete --contains \"{shown}\""),
        "     If fish answers with an error, you have an alias or function called `history`: type `env XDG_CONFIG_HOME=/dev/null fish` first.".to_string(),
        "     In Terminal on macOS each window has a history file of its own, and copies stay behind. There, type this line in place of the one above, and do step 3 in each file (Ctrl+X goes on to the next one):".to_string(),
        "       zsh:   unset HISTFILE; nano ~/.zsh_history ~/.zsh_sessions/*.history".to_string(),
        "       bash:  unset HISTFILE; nano ~/.bash_history ~/.bash_sessions/*.history".to_string(),
        "     If zsh says `no matches found`, leave out the second name.".to_string(),
        format!("  3. bash or zsh: find each line with `{shown}` (Ctrl+W), delete it whole (Ctrl+K), save (Ctrl+O, Enter) and leave (Ctrl+X). A command typed on several lines: delete all of them."),
        "     fish: type the number of each command that holds the secret, then Enter.".to_string(),
        "     If nothing is found (two blanks, an alias or a line break can hide the command), search for a shorter part of it, or in nano read the newest lines, at the end of the file (Alt+/).".to_string(),
        "     zsh can put a plain file in the place of a history file that is a link, and the file that the link led to keeps the command: edit that file too.".to_string(),
        "  4. Close that terminal, open a new one, and look in the history again.".to_string(),
        "Search for the command, never for the secret: typing the secret would put it there again. Any other editor will do. If the editor shows an empty file, your shell keeps no history file (on macOS, see step 2).".to_string(),
        "and `shred -u` any file you pasted it from.".to_string(),
    ]
    .join("\n      ")
}
