# Luk IDE for Windows

Open **Luk IDE.exe** in the parent folder. Keep the ide directory beside luk.exe. Start with welcome.luk, press F5 and edit the greeting. This local installation uses the existing Rust interpreter, a Rust launcher, embedded Python 3.12 and PySide6 Essentials 6.8.3. No server or account is required.

| Action | Shortcut |
| --- | --- |
| Run the current buffer | F5 |
| Stop the active program or REPL | Shift+F5 |
| Check syntax without running | F6 |
| Search commands | Ctrl+K |
| New, open, save, save as | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S |
| Open a workspace folder | Ctrl+Shift+O |
| Find, then next match | Ctrl+F, Enter |
| Toggle focus mode | Ctrl+Shift+F |
| Start a persistent REPL | Ctrl+R |
| Bundle a new Windows executable with the interpreter | Ctrl+Shift+B |
| Zoom in or out | Ctrl+= or Ctrl+- |

Try examples/start.luk and enter a name in the input field. In the REPL use a blank line to finish a block and :quit to exit. Stop the active session before running another file.

The explorer shows top-level .luk files from the chosen folder and the example library. Use Save as for a personal copy of an example. File dialogs accept files on the installation drive. Unsaved code runs from a temporary file beside its source so relative imports work. Save imported files first. The IDE stops programs after 2 MB of output. It does not sandbox programs. Run trusted code only.

The local runtime and user workspace are excluded from source control except for the welcome example. To run from source, place a Windows Python 3.12 runtime with PySide6 Essentials and shiboken6 6.8.3 under ide/runtime, build luk.exe in rust, then run ide/runtime/python.exe -B ide/studio.py from rust. For UI tests use QT_QPA_PLATFORM=offscreen and ide/test_ide.py. Build the Windows launcher from launcher.rs with rustc and run icon.py from rust to embed luk.ico. Font licenses are in fonts.


## Working with Luk AI

Luk AI opens beside the editor. Type a request and press Ctrl+Enter. Try “Print squares from 1 through 5 using a loop.” Once a draft arrives, send “Change it to use 1 through 3” in Follow up mode. This sends the latest preview and the new instruction. Use New tab to keep an independent, unsaved copy. Press F5 when you want to run it.

Select one or more lines and press Ctrl+I to ask for a replacement. Without a selection, Ctrl+I chooses the full file. Review the proposed change using the diff button beside Copy. Red lines are removed and mint lines are added. Apply edit changes the open buffer in one undo step. A selection request replaces complete lines, including partially selected ones. Subsequent follow-ups can change the full draft. If the original buffer changed during generation, use New tab or start another edit.

Use Fix with AI in Output after checking or running the active file. It prepares an edit prompt with the last 900 characters of the console. Review the context, then submit with Ctrl+Enter. The history button restores one of the last 20 prompts and replies from this session. Restored replies open as new drafts. The plus button clears the current draft. History is kept in memory until exit.

The model works locally and can make mistakes. The syntax check does not validate a program's behavior. Always review code before running it.

| Workspace shortcuts | Action |
| --- | --- |
| Ctrl+J | Toggle Luk AI |
| Ctrl+Enter in the prompt | Send a request |
| Ctrl+I | Edit this file or selected lines |
| Ctrl+Shift+I | Prepare a console repair |
| Ctrl+P | Find a file in the workspace or examples |
| Ctrl+Alt+O | Jump to a function or class |
| Ctrl+G | Go to line |
| Ctrl+H | Find and replace |
| Ctrl+/ | Toggle line comments |
| Ctrl+B | Toggle files |
| Ctrl+Shift+F | Enter focus mode or restore previous panels |


## Luk AI and writing assistance

Press Ctrl+J or click Luk AI. New program creates a draft. Edit current file includes your current buffer and proposes a complete replacement. Explain current file can give a built-in line guide for simple cases or answer a question with the model. The console is included only when selected. Try “Print squares from 1 through 5 using a loop”. Review the draft, choose New tab, then press F5. For changes to the same file, choose Apply edit. Ctrl+Z undoes one application. Save with Ctrl+S. Applying a draft never runs it.

Generation is local. The model can produce errors and unsupported constructs. The IDE checks the draft with luk.exe check and requests one correction on syntax failure. Change invalid code in the preview to recheck it. Syntax checks cannot guarantee correct results. Drafts are single-file and cannot import modules. The model receives the prompt as a process argument on the local computer. Do not include secrets. A request times out after two minutes. Stop cancels active generation.

Inline suggestions are deterministic, based on Luk snippets and names from your editor. Type aga, kaa, lik or a prefix of your own variable at the end of a line. Ctrl+Space requests suggestions, arrows select, Tab accepts and Escape dismisses. An opening parenthesis after a known function shows a signature. Try the examples in [the programming guide](../EXPANDED.md).

### Optional local model files

On this A: installation the CPU runner and model are configured. They are separate from the source repository. For another Windows x64 install, place the extracted llama.cpp CPU files in rust/.tools/lukllama next to rust/.tools/qwen.gguf. Keep the runtime DLLs beside llama-completion.exe.

- [llama.cpp b13665 CPU build](https://github.com/ggml-org/llama.cpp/releases/tag/b13665) uses the win-cpu-x64 zip with SHA-256 9a0ff002897762f7b34addbd3db21062c21d794197024d5fc8156325374348be.
- [Qwen2.5 Coder 0.5B Instruct GGUF](https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF) uses qwen2.5-coder-0.5b-instruct-q4_k_m.gguf with SHA-256 1d9614638d18024d0fbb36575a15f1302a3adf044df10345688ec4f6e1c4ff32.

Run ide/test_assist.py with the bundled Python and QT_QPA_PLATFORM=offscreen for editor tests. Add model as an argument for local inference tests.

