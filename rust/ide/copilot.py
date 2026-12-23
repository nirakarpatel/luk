from workspace_ui import icon,tool
from PySide6.QtWidgets import QApplication,QFrame,QStackedWidget,QMenu,QDialog
from PySide6.QtGui import QShortcut,QKeySequence,QTextCharFormat,QColor
"""Luk AI. Local inference, review before applying, no automatic execution."""
import re,tempfile,os
from pathlib import Path
from PySide6.QtCore import QProcess,Qt,QTimer
from PySide6.QtGui import QTextCursor
from PySide6.QtWidgets import (QWidget,QVBoxLayout,QHBoxLayout,QPushButton,QPlainTextEdit,
 QLabel,QComboBox,QCheckBox)
GUIDE="""You write programs in Luk. Output only the complete Luk program, without Markdown or explanations.
Luk accepts basic Python syntax for def, if, else, while, for, return and print. Use four spaces. No imports, f-strings, comprehensions, input without a prompt, type annotations or main guard. Use + text(x) to join numbers to strings. Variables use =. Available functions include number, int, text, input, range, len, sum, mean, min, max, sqrt, pow, abs, upper, lower, sorted. Lists use [1, 2] and items.push(value). Use % for remainder. No Python libraries.
Luk examples:
# Add two numbers
def add(a, b):
    return a + b
print(add(5, 7))

# Print squares
for i in range(1, 6):
    print(i * i)

# Greet someone
name = input("Name? ")
print("Hello " + name)
"""
def cleanup(raw):
 s=raw.replace('\r\n','\n').split('<|im_end|>')[0].strip().removesuffix('[end of text]').strip()
 m=re.search(r'\x60\x60\x60[^\n]*\n(.*?)(?:\x60\x60\x60|$)',s,re.S)
 if m:s=m[1].strip()
 # Translate only leading statements. Quoted text is untouched.
 for key,repl in [('def','kaam'),('return','wapas'),('print','dikhao'),('if','agar'),('else','warna'),('while','jabtak')]:
  s=re.sub(r'(?m)^([ \t]*)'+key+r'(?=[ (:\t])',r'\g<1>'+repl,s)
 s=re.sub(r'(?m)^([ \t]*)for (\w+) in (.+):[ \t]*$',r'\1har \2 mein \3',s)
 s=re.sub(r'(?m)^([ \t]*)kaam (\w+)\(([\w ,]+)\):[ \t]*$',r'\1kaam \2 lo \3',s)
 return s
def facts(src):
 facts=[]
 for i,line in enumerate(src.splitlines(),1):
  t=line.strip()
  if re.match(r'^(?:dikhao|dikha|bolo|likho|print)\b',t):
   output=re.search(r'\(\s*(\w+)\s*\*\s*\1\s*\)',t)
   facts.append(f'Line {i} prints the square of {output[1]}.' if output else f'Line {i} prints output.')
  m=re.match(r'(?:har|for) (\w+) (?:mein|in) range\((\d+),\s*(\d+)\)',t)
  if m:
   name,a,b=m.groups()
   facts.append(f'Line {i} loops over {name} from {a} up to {b} (exclusive).')
  if re.match(r'^(?:kaam|def|function) ',t):facts.append(f'Line {i} defines {t.split()[1].split("(")[0]}.')
 return '\n'.join(facts[:12])
class Assistant(QWidget):
 def __init__(self,host,root,here):
  super().__init__();self.host=host;self.root=root;self.here=here;self.child=None;self.target=None
  self.setAttribute(Qt.WA_StyledBackground,True);self.setMinimumWidth(337);self.setMaximumWidth(620);self.setObjectName('side')
  self.region=None;self.history=[];self.last='';self.explain=False;self.editing=False;self.continuation=False
  layout=QVBoxLayout(self);layout.setContentsMargins(15,10,15,14);layout.setSpacing(10)
  def row(parent=layout):
   r=QHBoxLayout();r.setSpacing(5);parent.addLayout(r);return r
  def label(text,style='dim'):
   l=QLabel(text);l.setTextFormat(Qt.PlainText);l.setObjectName(style);return l
  def button(r,name,fn,style='check'):
   b=QPushButton(name);b.setObjectName(style);b.setCursor(Qt.PointingHandCursor);b.clicked.connect(lambda:fn());r.addWidget(b);return b
  bar=row();mark=label('');mark.setPixmap(icon('star','#8ef2c5').pixmap(20,20));bar.addWidget(mark);bar.addWidget(label(' Luk AI','section'));bar.addStretch()
  self.recent=tool('history','Recent prompts',self.historyMenu);self.reset=tool('new','New conversation',self.clearThread)
  for b in [self.recent,self.reset,tool('close','Hide Luk AI',host.toggleAI)]:bar.addWidget(b)
  self.stack=QStackedWidget();self.stack.setStyleSheet('QStackedWidget{background:transparent}');layout.addWidget(self.stack,1)
  home=QWidget();home.setObjectName('side');self.stack.addWidget(home);h=QVBoxLayout(home);h.setContentsMargins(5,0,5,0);h.setSpacing(4);h.addStretch()
  h.addWidget(label('What are we building?','headline'));h.addSpacing(6)
  sub=label('Write a prompt or start with a file.');h.addWidget(sub);h.addSpacing(16)
  for key,name,action in [('code','Build a new program','new'),('file','Explain this file','explain'),('fix','Fix the last error','fix')]:
   b=tool(key,name,lambda action=action:self.prepare(action),'  '+name,'#8be5c2');b.setObjectName('idea');h.addWidget(b)
  h.addStretch()
  work=QWidget();work.setObjectName('side');self.stack.addWidget(work);w=QVBoxLayout(work);w.setContentsMargins(0,0,0,0);w.setSpacing(7)
  self.question=label('Draft','section');self.question.setWordWrap(True);self.question.setMaximumHeight(56);w.addWidget(self.question)
  self.preview=QPlainTextEdit();self.preview.setObjectName('draft');self.preview.document().setDocumentMargin(12);w.addWidget(self.preview,1)
  self.preview.textChanged.connect(self.changed)
  actions=row(w);self.copy=tool('copy','Copy answer',lambda:QApplication.clipboard().setText(self.preview.toPlainText()))
  self.compare=tool('diff','Review changes',self.diff)
  actions.addWidget(self.copy);actions.addWidget(self.compare);actions.addStretch()
  self.open=button(actions,'New tab',lambda:self.apply(False))
  self.applyBtn=button(actions,'Apply edit',lambda:self.apply(True),'run')
  self.open.setEnabled(False);self.applyBtn.setEnabled(False)
  self.status=label('');self.status.setWordWrap(True);self.status.setMaximumHeight(58)
  self.status.setStyleSheet('color:#9edfc4;font:9pt Inter;');layout.addWidget(self.status)
  self.context=label('');layout.addWidget(self.context)
  card=QFrame();card.setObjectName('compose');layout.addWidget(card)
  composer=QVBoxLayout(card);composer.setContentsMargins(9,8,9,9);composer.setSpacing(6)
  self.prompt=QPlainTextEdit();self.prompt.setObjectName('prompt');self.prompt.setFixedHeight(78)
  self.prompt.setPlaceholderText('Ask Luk to write code…');composer.addWidget(self.prompt)
  self.useOutput=QCheckBox('Console');self.useOutput.setToolTip('Include the last 900 characters of console output')
  self.useOutput.setStyleSheet('QCheckBox::indicator{width:11px;height:11px;border:1px solid #697884;border-radius:3px}QCheckBox::indicator:checked{background:#88f7c2}')
  controls=row(composer);self.mode=QComboBox();self.mode.addItems(['New program','Edit file','Explain','Follow up','Edit selection'])
  self.mode.currentIndexChanged.connect(self.contextLabel)
  controls.addWidget(self.mode);controls.addWidget(self.useOutput);controls.addStretch()
  self.go=tool('send','Generate (Ctrl+Enter)',self.generate,col='#10261d');self.go.setObjectName('send')
  self.stop=tool('stop','Stop generation',self.cancel,col='#ff9999');self.stop.hide()
  controls.addWidget(self.go);controls.addWidget(self.stop)
  foot=row();foot.addWidget(label('Qwen 0.5B   ·   Local CPU'));foot.addStretch();foot.addWidget(label('Ctrl + Enter'))
  for key in ['Ctrl+Return','Ctrl+Enter']:
   sc=QShortcut(QKeySequence(key),self.prompt);sc.setContext(Qt.WidgetShortcut);sc.activated.connect(self.generate)
  self.timer=QTimer(self);self.timer.setSingleShot(True);self.timer.timeout.connect(self.cancel)
  self.review=QTimer(self);self.review.setSingleShot(True);self.review.timeout.connect(self.check)
  host.tabs.currentChanged.connect(self.contextLabel);self.contextLabel()
 def contextLabel(self,*_):
  e=self.host.ed();m=self.mode.currentIndex()
  self.context.setText(['New unsaved program','Editing   /   '+(e.title if e else ''),'Explaining   /   '+(e.title if e else ''),'Refine the last draft','Replace selected lines'][m])
 def prepare(self,action):
  if self.child:return
  if action=='fix' and (getattr(self.host,'running_editor',None)!=self.host.ed() or getattr(self.host,'checkedSource',None)!=self.host.ed().toPlainText()):
   self.status.setText('Run or check this tab first.');return
  self.mode.setCurrentIndex({'new':0,'explain':2,'edit':4 if self.host.ed().textCursor().hasSelection() else 1,'fix':1}[action]);self.useOutput.setChecked(action=='fix')
  if action=='fix' and not self.host.console.toPlainText().strip():
   self.status.setText('Run your program or check syntax first.');return
  self.prompt.setPlainText({'fix':'Fix the error shown in the console. Keep the other behavior unchanged.','edit':'','new':'','explain':''}[action])
  self.prompt.setFocus()
  if action=='explain':self.generate()
 def clearThread(self):
  if self.child:return
  self.review.stop();self.preview.clear();self.review.stop();self.prompt.clear();self.mode.setCurrentIndex(0)
  self.useOutput.setChecked(False);self.stack.setCurrentIndex(0);self.status.clear();self.last='';self.prompt.setFocus()
 def historyMenu(self):
  menu=QMenu(self)
  for request,answer,explain in self.history[::-1]:
   a=menu.addAction(request.replace('\n',' ')[:49]);a.triggered.connect(lambda _,v=(request,answer,explain):self.restore(*v))
  if not self.history:menu.addAction('No prompts yet').setEnabled(False)
  menu.exec(self.recent.mapToGlobal(self.recent.rect().bottomLeft()));menu.deleteLater()
 def restore(self,request,answer,explain):
  if self.child:return
  self.editing=False;self.explain=explain;self.last=answer if not explain else ''
  self.busy(False);self.question.setText(request);self.stack.setCurrentIndex(1);self.prompt.clear()
  self.open.setEnabled(False);self.applyBtn.setEnabled(False);self.compare.setEnabled(False)
  self.preview.setPlainText(answer);self.mode.setCurrentIndex(2 if explain else 3)
  self.status.setText('Restored from this session')
 def diff(self):
  import difflib
  if not self.editing:return
  d=QDialog(self);d.setWindowTitle('Review proposed changes');d.resize(820,565);l=QVBoxLayout(d)
  out=QPlainTextEdit();out.setReadOnly(True);out.setLineWrapMode(QPlainTextEdit.NoWrap);l.addWidget(out)
  changes=list(difflib.unified_diff(self.source.splitlines(),self.preview.toPlainText().splitlines(),fromfile='Current file',tofile='Proposed edit',lineterm=''))
  c=out.textCursor()
  for line in changes or ['No line changes']:
   fmt=QTextCharFormat();fmt.setForeground(QColor({'+':'#94f2bf','-':'#ff989d','@':'#9baefb'}.get(line[:1],'#b0b8c5')))
   c.insertText(line+'\n',fmt)
  out.moveCursor(QTextCursor.Start);d.exec();d.deleteLater()
 def changed(self):
  self.applyBtn.setEnabled(False);self.open.setEnabled(False)
  if not self.child and not self.explain:self.review.start(360)
 def cancel(self):
  self.timer.stop();self.review.stop()
  if self.child:
   p=self.child;self.child=None;p.kill();p.waitForFinished(1800);p.deleteLater()
   self.status.setText('Generation stopped.');self.busy(False)
 def busy(self,active):
  self.go.setVisible(not active);self.stop.setVisible(active);self.reset.setEnabled(not active);self.recent.setEnabled(not active)
  self.compare.setEnabled(not active and self.editing);self.applyBtn.setVisible(self.editing);self.compare.setVisible(self.editing);self.copy.setEnabled(not active)
  self.go.setEnabled(not active);self.stop.setEnabled(active);self.mode.setEnabled(not active)
  self.preview.setReadOnly(active or self.explain)
 def generate(self):
  if self.child:return
  prompt=self.prompt.toPlainText().strip()
  if not prompt and self.mode.currentIndex()!=2:self.status.setText('Enter a request first.');return
  if self.mode.currentIndex()!=3 and self.mode.currentIndex()!=0 and len(self.host.ed().toPlainText())>6000 and self.mode.currentIndex()!=4:
   self.status.setText('Select up to 6,000 characters for a smaller edit.');return
  self.currentPrompt=prompt or 'Explain this file'
  self.continuation=self.mode.currentIndex()==3
  if self.continuation:
   if not self.last or self.explain:
    self.status.setText('Generate a program first.');return
   prompt='Previous Luk draft:\n'+self.preview.toPlainText()+'\n\nRevise it. Return the entire program. Request: '+prompt
  else:
   self.target=self.host.ed();self.source=self.target.toPlainText()
  self.open.setEnabled(False);self.applyBtn.setEnabled(False);self.compare.setEnabled(False)
  self.stack.setCurrentIndex(1);self.question.setText(self.currentPrompt[:130]);self.question.setToolTip(self.currentPrompt[:500])
  self.explain=self.mode.currentIndex()==2;self.editing=self.mode.currentIndex() in (1,4) or self.continuation and self.editing
  self.region=None
  if self.mode.currentIndex()==4:
   c=self.target.textCursor()
   if not c.hasSelection():self.status.setText('Select lines in the editor first.');return
   doc=self.target.document();i=doc.findBlock(c.selectionStart()).blockNumber();j=doc.findBlock(c.selectionEnd()-1).blockNumber()
   lines=self.source.split('\n');part='\n'.join(lines[i:j+1])
   if len(part)>6000:self.status.setText('Select fewer lines.');return
   self.region=(lines[:i],lines[j+1:],re.match(' *',lines[i])[0])
   part=re.sub(r'(?m)^(\s*)(?:bolo|dikhao|dikha)\s+(\w+)\s*$',r'\1print(\2)',part)
   prompt='Replace this code:\n'+part+'\nInstruction: '+prompt+'\nReturn just the new lines, no explanation.'
  elif not self.continuation and (self.editing or self.explain):
   if len(self.source)>6000:self.status.setText('This model supports edits to files up to 6,000 characters.');return
   prompt='Current Luk code:\n'+self.source+'\n\nRequest: '+(prompt or 'Explain the program step by step.')
  if self.useOutput.isChecked():prompt+='\nConsole:\n'+self.host.console.toPlainText()[-900:]
  if len(prompt)>8200:self.status.setText('Shorten your request.');return
  if self.explain:
   self.notes=facts(self.source)
   if self.notes and len(self.notes.splitlines())==len([line for line in self.source.splitlines() if line.strip()]) and not self.prompt.toPlainText().strip():
    self.review.stop();self.busy(False);self.preview.setPlainText(self.notes)
    self.open.setEnabled(False);self.applyBtn.setEnabled(False)
    self.status.setText('Line guide • enter a question for AI details');self.remember();return
   prompt+='\nKnown facts:\n'+self.notes
  self.request=prompt;self.attempt=0;self.start(prompt)
 def start(self,prompt):
  tools=self.root/'.tools';model=tools/'qwen.gguf';exe=tools/'lukllama'/'llama-completion.exe'
  if not exe.exists() or not model.exists():
   self.status.setText('Local model missing. See ide/README.md for installation.');return
  system=GUIDE if not self.explain else 'Give a brief summary in two sentences. Use the known facts. dikhao is a built-in output statement. kaam means function, wapas return, agar if, bolo and likho print, har for, mein in. Explain only.'
  if not self.explain and (self.editing or self.continuation):
   system=GUIDE.split('Luk examples:')[0]+'\nOnly return the requested replacement. Preserve variable names and scope. Never add examples.'
  msg='<|im_start|>system\n'+system+'<|im_end|>\n<|im_start|>user\n'+prompt.replace('<|','< |')+'<|im_end|>\n<|im_start|>assistant\n'
  if self.region:msg+='\x60\x60\x60luk\n'
  self.review.stop();self.busy(True);self.preview.clear();self.open.setEnabled(False);self.applyBtn.setEnabled(False)
  self.status.setText('Checking and repairing the draft…' if self.attempt else 'Generating locally…')
  p=self.child=QProcess(self);p.setWorkingDirectory(str(tools));self.raw=bytearray()
  p.readyReadStandardOutput.connect(lambda:self.read(p))
  p.finished.connect(lambda code,status:self.finish(p,code))
  p.errorOccurred.connect(lambda err:self.finish(p,-1) if err==QProcess.FailedToStart else None)
  self.timer.start(120000)
  p.start(str(exe),['-m',str(model),'-c','4096','-n','140' if self.explain else '512','-t','4','--seed','42','--temp','0.18','--no-warmup','--no-display-prompt','--no-conversation','--no-escape','--simple-io','-p',msg])
 def read(self,p):
  if self.child!=p:return
  self.raw.extend(bytes(p.readAllStandardOutput()))
  self.preview.setPlainText(self.raw.decode('utf8','ignore'));self.preview.moveCursor(QTextCursor.End)
 def remember(self):
  answer=self.preview.toPlainText()
  self.history=(self.history+[(self.currentPrompt,answer,self.explain)])[-20:]
  self.last=answer if not self.explain else ''
  if self.prompt.toPlainText().strip()==self.currentPrompt:self.prompt.clear()
  if not self.explain:self.mode.setCurrentIndex(3)
  self.preview.moveCursor(QTextCursor.Start)
 def finish(self,p,code):
  if self.child!=p:return
  self.timer.stop();self.read(p);self.child=None;p.deleteLater();self.busy(False)
  if code or not self.raw.strip():self.status.setText('Generation failed. Try a shorter prompt.');return
  if self.explain:
   self.status.setText('Local explanation • verify the details')
   if self.notes:self.preview.setPlainText(self.notes+'\n\nModel notes\n'+self.preview.toPlainText())
   self.remember();return
  draft=cleanup(self.raw.decode('utf8','replace').split('\x60\x60\x60')[0] if self.region else self.raw.decode('utf8','replace'))
  if self.region:
   before,after,indent=self.region
   draft='\n'.join(before+[indent+x for x in draft.splitlines()]+after)
  self.preview.setPlainText(draft);self.review.stop();self.check(True)
  if not self.child:self.remember()
 def check(self,retry=False):
  if self.child or self.explain:return
  src=self.preview.toPlainText()
  if not src.strip():self.status.setText('Empty draft');return
  if re.search(r'(?m)^(?:import|lao)\s',src):self.status.setText('Keep the draft self-contained. Remove imports before applying.');return
  tmp=None
  try:
   with tempfile.NamedTemporaryFile(dir=self.here/'cache',suffix='.luk',mode='w',encoding='utf8',delete=False) as f:
    tmp=Path(f.name);f.write(src)
   proc=QProcess();proc.setProcessChannelMode(QProcess.MergedChannels)
   proc.start(str(self.root/'luk.exe'),['check',str(tmp)])
   if not proc.waitForFinished(1800):
    proc.kill();proc.waitForFinished(500);self.status.setText('Syntax check unavailable.');return
   error=bytes(proc.readAllStandardOutput()).decode('utf8','replace').replace(str(tmp),'Draft').strip()
   valid=proc.exitCode()==0
  except OSError as e:self.status.setText(str(e));return
  finally:
   if tmp:tmp.unlink(missing_ok=True)
  if not valid and retry and not self.attempt and not self.region:
   self.attempt=1
   self.start(self.request[:3900]+'\nRewrite this invalid draft:\n'+src[:2400]+'\nFix: '+error[:220]);return
  self.status.setText('Syntax OK • review logic before running' if valid else error[:200])
  self.open.setEnabled(valid);self.applyBtn.setEnabled(valid and self.editing)
 def apply(self,replace):
  if replace:
   if self.target!=self.host.ed() or self.host.ed().toPlainText()!=self.source:
    self.status.setText('File changed. Open the draft in a new tab.');return
  else:self.host.new()
  e=self.host.ed();c=e.textCursor();c.beginEditBlock();c.select(QTextCursor.Document);c.insertText(self.preview.toPlainText());c.endEditBlock();e.setTextCursor(c);e.setFocus()
  self.status.setText('Unsaved • Ctrl+Z to undo • F5 to run')
  self.target=e;self.source=e.toPlainText();self.editing=True;self.applyBtn.setEnabled(False)



