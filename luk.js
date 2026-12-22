class Context {
    constructor(parent = null) {
      this.vars = {};
      this.parent = parent;
    }
    get(name) {
      if (name in this.vars) return this.vars[name];
      if (this.parent) return this.parent.get(name);
      throw new Error(`Variable "${name}" is not defined.`);
    }
    set(name, value) {
      this.vars[name] = value;
    }
    has(name) {
      return name in this.vars || (this.parent && this.parent.has(name));
    }
  }
  
  function evalExpr(expr, context) {
    try {
      let sanitized = expr.replace(/[a-zA-Z_]\w*/g, (name) => {
        if (keywords.includes(name)) throw new Error(`Keyword "${name}" cannot be used as variable.`);
        if (context.has(name)) return context.get(name);
        throw new Error(`Variable "${name}" is not defined in expression.`);
      });
  
      if (/[^0-9+\-*/(). <>!=&|^% ]/.test(sanitized)) {
        throw new Error("Invalid characters in expression.");
      }
  
      return Function('"use strict";return (' + sanitized + ')')();
    } catch (e) {
      throw new Error("Error evaluating expression: " + e.message);
    }
  }
  
  function tokenizeProgram(code) {
    return code.split('\n').filter(line => line.trim() !== "" && !line.trim().startsWith("#"));
  }
  
  function getIndent(line) {
    return (line.match(/^(\s*)/) || [""])[0].length;
  }
  
  const keywords = ["dekhao", "rakh", "agar", "nahin_to", "jabtak"];
  
  function runBlock(lines, startIndex = 0, indentLevel = 0, context = new Context()) {
    let output = [];
    let i = startIndex;
  
    while (i < lines.length) {
      let line = lines[i];
      let lineIndent = getIndent(line);
      if (lineIndent < indentLevel) break;
      if (lineIndent > indentLevel) throw new Error("Unexpected indent at line " + (i + 1));
  
      let content = line.trim();
      try {
        if (content.startsWith("dekhao ")) {
          let expr = content.slice(7).trim();
          output.push(expr.startsWith("\"") && expr.endsWith("\"") ? expr.slice(1, -1) : evalExpr(expr, context));
          i++;
  
        } else if (content.startsWith("rakh ")) {
          let match = content.match(/^rakh\s+([a-zA-Z_]\w*)\s*=\s*(.+)$/);
          if (!match) throw new Error("Invalid rakh declaration syntax.");
          context.set(match[1], evalExpr(match[2], context));
          i++;
  
        } else if (content.startsWith("agar ")) {
          let cond = evalExpr(content.slice(4).trim(), context);
          let ifStart = i + 1;
          let ifEnd = ifStart;
          while (ifEnd < lines.length && getIndent(lines[ifEnd]) > indentLevel) ifEnd++;
  
          let elseStart = ifEnd;
          let hasElse = elseStart < lines.length && lines[elseStart].trim() === "nahin_to";
          let elseBlockStart = hasElse ? elseStart + 1 : null;
          let elseBlockEnd = elseBlockStart;
          if (hasElse) {
            elseBlockEnd = elseBlockStart;
            while (elseBlockEnd < lines.length && getIndent(lines[elseBlockEnd]) > indentLevel) elseBlockEnd++;
          }
  
          if (cond) {
            output.push(...runBlock(lines, ifStart, indentLevel + 2, context));
          } else if (hasElse) {
            output.push(...runBlock(lines, elseBlockStart, indentLevel + 2, context));
          }
  
          i = hasElse ? elseBlockEnd : ifEnd;
  
        } else if (content.startsWith("jabtak ")) {
          let condition = content.slice(7).trim();
          let loopStart = i + 1;
          let loopEnd = loopStart;
          while (loopEnd < lines.length && getIndent(lines[loopEnd]) > indentLevel) loopEnd++;
          let limit = 1000;
          while (evalExpr(condition, context) && limit-- > 0) {
            output.push(...runBlock(lines, loopStart, indentLevel + 2, context));
          }
          if (limit <= 0) output.push("Error: Possible infinite loop detected.");
          i = loopEnd;
  
        } else {
          evalExpr(content, context);
          i++;
        }
      } catch (err) {
        output.push("Error at line " + (i + 1) + ": " + err.message);
        break;
      }
    }
  
    return output;
  }
  
  // UI
  const codeInput = document.getElementById("code-input");
  const runButton = document.getElementById("run-button");
  const outputDiv = document.getElementById("output");
  
  function runCode() {
    outputDiv.textContent = "";
    const lines = tokenizeProgram(codeInput.value);
    try {
      const results = runBlock(lines);
      outputDiv.textContent = results.join("\n");
    } catch (err) {
      outputDiv.textContent = "Error: " + err.message;
    }
  }
  
  runButton.addEventListener("click", runCode);
  
  // Sample program
  codeInput.value = `# Luk language sample
rakh x = 0
jabtak x < 5
  dekhao "Ginti hai:"
  dekhao x
  rakh x = x + 1

agar x == 5
  dekhao "Ginti poori hui"
nahin_to
  dekhao "Ginti adhuri hai"
`;

  