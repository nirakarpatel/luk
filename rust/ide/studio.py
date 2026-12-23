from pathlib import Path
import os,sys,re,codecs,time,tempfile
HERE=Path(__file__).resolve().parent
ROOT=HERE.parent
WORK=HERE/'workspace'
WORK.mkdir(exist_ok=True)
CACHE=HERE/'cache'
CACHE.mkdir(exist_ok=True)
for k in ('TEMP','TMP','HOME','APPDATA','LOCALAPPDATA','USERPROFILE','XDG_CACHE_HOME'):os.environ[k]=str(CACHE)
os.chdir(ROOT)
sys.path.insert(0,str(HERE))
from hints import Suggestions,block
from workspace_ui import WorkTools,STYLE,tool,icon
from copilot import Assistant
from PySide6.QtWidgets import *
from PySide6.QtCore import *
from PySide6.QtGui import *
app=QApplication(sys.argv)
for font in (HERE/'fonts').glob('*.ttf'):QFontDatabase.addApplicationFont(str(font))
app.setStyle('Fusion')
app.setWindowIcon(QIcon(str(HERE/'luk.ico')))
app.setStyleSheet("""
QWidget {background:#101218;color:#e5e8ef;font:10pt 'Inter';border:0}
QLabel {background:transparent}
QWidget#top,QWidget#status {background:#15181f}
QWidget#side,QTreeWidget {background:#15171b}
QLabel#dim {color:#9da6b9;font-size:9pt;font-weight:600}
QLabel#brand {font-size:14pt;font-weight:650}
QPushButton {background:transparent;padding:7px 12px;border-radius:6px;font-weight:500;color:#ccd2de}
QPushButton:hover,QTabBar::tab:hover {background:#242a35;color:white}
QPushButton#run {background:#88f7c2;color:#10261e;font-weight:700;padding:8px 23px}
QPushButton#run:hover {background:#adffda}
QPushButton#stop {background:#ff949d;color:#30131d}
QPushButton#check,QPushButton#search,QLineEdit {background:#1b1f28;border:1px solid #363b47;border-radius:7px;padding:7px 13px}
QPushButton#search {text-align:left;color:#afb7c5}
QPushButton#check:hover,QPushButton#search:hover {border-color:#88f7c2}
QLineEdit:focus {border-color:#538b79}
QTreeWidget::item,QListWidget::item {height:33px;border-radius:6px;padding-left:5px}
QTreeWidget::item:selected,QListWidget::item:selected {background:#254038;color:#dbfff1}
QTreeWidget::item:hover {background:#242b34}
QTabBar::close-button {image:url(ide/close.svg);width:14px;height:14px}
QTabBar::close-button:hover {background:#394153}
QTabWidget::pane {border:0}
QTabBar::tab {padding:11px 17px;color:#9ba4b5;border-bottom:2px solid transparent}
QTabBar::tab:selected,QPushButton:checked {color:#ebfff6;background:#171b22;border-bottom:2px solid #88f7c2}
QPlainTextEdit {background:#101216;color:#e9edf6;selection-background-color:#3c5264;font:15pt 'JetBrains Mono'}
QPlainTextEdit#terminal {font:11pt 'JetBrains Mono'}
QSplitter::handle {background:#30343f}
QScrollBar {background:#12151b;width:10px;height:10px}
QScrollBar::handle {background:#343945;border-radius:4px;min-height:22px;min-width:22px}
QScrollBar::add-line,QScrollBar::sub-line {width:0;height:0}
QToolTip {color:white;background:#272d39;padding:6px}
""" + STYLE)
def box(parent=None,h=False,gap=0,pad=(0,0,0,0)):
 l=(QHBoxLayout if h else QVBoxLayout)(parent)
 l.setSpacing(gap);l.setContentsMargins(*pad)
 return l
def label(text,name='dim'):
 x=QLabel(text);x.setObjectName(name);return x
def btn(text,action,name='',tip=''):
 b=QPushButton(text);b.setObjectName(name);b.setCursor(Qt.PointingHandCursor)
 b.clicked.connect(lambda:action())
 if tip:b.setToolTip(tip)
 return b
class Colors(QSyntaxHighlighter):
 pattern=re.compile(r"""#.*|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\b(?:phir|likho|suno|lo|agar|nahi|toh|warna|hai|baar|kaam|wapas|har|mein|maan|lo|jabtak|jab|tak|sach|jhooth|if|else|for|in|while|return|def|let|import|lao|fn|repeat|true|false|\d+)\b|\b(?:bolo|dikha|dikhao|print|pucho|mujhse)\b|\b\w+(?=\s*\()""")
 def highlightBlock(self,text):
  for m in self.pattern.finditer(text):
   s=m[0]
   color='#86b99b' if s.startswith('#') else '#ffbb94' if s[0] in "\"'" else '#74e8d1' if s in ('bolo','dikhao','dikha','print','pucho','mujhse') or text[m.end():].lstrip().startswith('(') else '#ce9aff'
   self.setFormat(len(text[:m.start()].encode('utf-16-le'))//2,len(s.encode('utf-16-le'))//2,QColor(color))
class Gutter(QWidget):
 def paintEvent(self,event):
  e=self.parent();p=QPainter(self);p.fillRect(self.rect(),QColor('#101216'))
  p.setFont(e.font());b=e.firstVisibleBlock()
  while b.isValid():
   y=int(e.blockBoundingGeometry(b).translated(e.contentOffset()).top())
   if y>self.height():break
   p.setPen(QColor('#a0f0cd' if b.blockNumber()==e.textCursor().blockNumber() else '#6e7689'))
   p.drawText(0,y,self.width()-14,e.fontMetrics().height(),Qt.AlignRight|Qt.AlignVCenter,str(b.blockNumber()+1))
   b=b.next()
class Editor(QPlainTextEdit):
 def __init__(self,path,src):
  super().__init__();self.path=path;self.original=src
  self.setLineWrapMode(QPlainTextEdit.NoWrap);self.setViewportMargins(64,0,0,0)
  self.gutter=Gutter(self);self.updateRequest.connect(lambda *_:self.gutter.update())
  self.document().setDocumentMargin(15);self.colors=Colors(self.document())
  self.suggest=Suggestions(self);self.setPlainText(src);self.cursorPositionChanged.connect(self.current);self.current()
 def current(self):
  s=QTextEdit.ExtraSelection();s.cursor=self.textCursor();s.cursor.clearSelection()
  s.format.setBackground(QColor('#171b20'));s.format.setProperty(QTextFormat.FullWidthSelection,True)
  self.setExtraSelections([s]);self.gutter.update()
 def resizeEvent(self,event):
  super().resizeEvent(event);self.gutter.setGeometry(0,0,64,self.height())
 def paintEvent(self,event):
  super().paintEvent(event)
  if hasattr(self,'suggest'):self.suggest.paint()
 def focusOutEvent(self,event):
  self.suggest.hide();super().focusOutEvent(event)
 def keyPressEvent(self,event):
  if self.suggest.key(event):return
  c=self.textCursor()
  if event.key()==Qt.Key_Tab and not c.hasSelection():
   self.insertPlainText(' '*(4-c.positionInBlock()%4));return
  if event.key() in (Qt.Key_Return,Qt.Key_Enter):
   s=c.block().text()[:c.positionInBlock()];self.insertPlainText('\n'+re.match(r' *',s)[0]+('    ' if block(s) else ''));return
  super().keyPressEvent(event)
class Studio(WorkTools,QWidget):
 def __init__(self):
  super().__init__();self.setWindowTitle('Luk IDE');self.resize(1440,860);self.setMinimumSize(910,580)
  self.proc=None;self.counter=0;self.folder=WORK;self.zoom=0;self.repl=False
  root=box(self);top=QWidget();top.setObjectName('top');root.addWidget(top)
  row=box(top,True,6,(14,9,15,9))
  logo=QLabel();logo.setPixmap(QPixmap(str(HERE/'luk.png')).scaled(32,32,Qt.KeepAspectRatio,Qt.SmoothTransformation))
  row.addWidget(logo);row.addWidget(label('Luk','brand'));row.addSpacing(15)
  for b in [tool('files','Files   Ctrl+B',lambda:self.panel(self.side)),tool('console','Console',lambda:self.panel(self.lower)),tool('folder','Open file   Ctrl+O',self.pick),tool('save','Save   Ctrl+S',self.save)]:row.addWidget(b)
  row.addStretch();search=btn('   Search commands         Ctrl K',self.palette,'search');search.setIcon(icon('search'))
  row.addWidget(search);row.addStretch()
  self.ai=tool('star','Toggle Luk AI   Ctrl+J',self.toggleAI,' Luk AI','#8ef2c5')
  row.addWidget(self.ai);row.addSpacing(5)
  row.addWidget(tool('check','Check syntax   F6',lambda:self.launch('check'),' Check'))
  self.run=btn('▶   Run',lambda:self.stop() if self.proc else self.launch(),'run','Run F5   /   Stop Shift+F5')
  row.addWidget(self.run)
  self.body=QSplitter();self.body.setChildrenCollapsible(False);self.body.setHandleWidth(1);root.addWidget(self.body,1)
  self.side=QWidget();self.side.setMinimumWidth(194);self.side.setMaximumWidth(340);self.side.setObjectName('side');side=box(self.side,False,8,(12,17,12,12))
  head=box(None,True,2);side.addLayout(head);head.addWidget(label('  Files','section'));head.addStretch()
  head.addWidget(tool('refresh','Refresh files',self.refresh));head.addWidget(tool('new','New file   Ctrl+N',self.new))
  self.filter=QLineEdit();self.filter.setPlaceholderText('Filter files');self.filter.textChanged.connect(self.filterFiles);side.addWidget(self.filter)
  self.tree=QTreeWidget();self.tree.setHeaderHidden(True);self.tree.setAllColumnsShowFocus(False);self.tree.setRootIsDecorated(True);self.tree.setIndentation(13);self.tree.setStyleSheet('QTreeWidget::branch:selected{background:#15171b}')
  self.tree.itemClicked.connect(self.clicked);side.addWidget(self.tree,1)
  side.addWidget(tool('folder','Choose folder',self.choosefolder,' Open folder'));side.addWidget(tool('expand','Ctrl+Shift+F',self.focusmode,' Focus mode'))
  self.body.addWidget(self.side)
  self.split=QSplitter(Qt.Vertical);self.split.setHandleWidth(1);self.body.addWidget(self.split)
  self.body.setSizes([242,1038]);self.body.setStretchFactor(1,1)
  upper=QWidget();u=box(upper);self.split.addWidget(upper)
  self.find=QLineEdit();self.find.setPlaceholderText('Find in file   •   Enter for next, Esc to close')
  self.find.returnPressed.connect(self.nextmatch);u.addWidget(self.find);self.find.hide()
  self.replaceBox=QWidget();rr=box(self.replaceBox,True,6,(5,4,5,5));u.addWidget(self.replaceBox);self.replaceBox.hide()
  self.sub=QLineEdit();self.sub.setPlaceholderText('Replace with');rr.addWidget(self.sub)
  rr.addWidget(btn('Replace',lambda:self.replaceText(False),'check'));rr.addWidget(btn('All',lambda:self.replaceText(True),'check'));rr.addWidget(tool('close','Close',self.hidefind))
  self.tabs=QTabWidget();self.tabs.setDocumentMode(True);self.tabs.tabBar().setDrawBase(False);self.tabs.setMovable(True);self.tabs.setTabsClosable(True)
  self.tabs.tabCloseRequested.connect(self.closetab);self.tabs.currentChanged.connect(self.status);u.addWidget(self.tabs)
  self.lower=QWidget();self.split.addWidget(self.lower);self.split.setSizes([456,245])
  l=box(self.lower);r=box(None,True,4,(12,3,12,3));l.addLayout(r)
  self.outbtn=btn('Output',self.output);self.replbtn=btn('REPL',lambda:self.launch('repl'))
  for b in [self.outbtn,self.replbtn]:b.setCheckable(True);r.addWidget(b)
  self.outbtn.setChecked(True);r.addStretch();self.state=label('Ready');r.addWidget(self.state);r.addSpacing(14)
  r.addWidget(tool('fix','Fix with AI',lambda:self.askAI('fix'),' Fix with AI'))
  r.addWidget(tool('clear','Clear output',lambda:self.console.clear()));r.addWidget(tool('close','Hide console',self.lower.hide))
  self.console=QPlainTextEdit();self.console.setObjectName('terminal');self.console.setReadOnly(True);self.console.setMaximumBlockCount(3000)
  self.console.document().setDocumentMargin(16);self.console.setPlaceholderText('Press F5 to run your program.');l.addWidget(self.console,1)
  self.input=QLineEdit();self.input.setPlaceholderText('Type input and press Enter');self.input.returnPressed.connect(self.send);l.addWidget(self.input);self.input.hide()
  footer=QWidget();footer.setObjectName('status');root.addWidget(footer);bar=box(footer,True,12,(18,7,18,7))
  self.where=label('');bar.addWidget(self.where,1);self.info=label('');bar.addWidget(self.info)
  self.assistant=Assistant(self,ROOT,HERE)
  self.assistant.highlight=Colors(self.assistant.preview.document())
  self.body.addWidget(self.assistant);self.body.setSizes([216,827,397]);self.split.setSizes([545,198])
  self.focusState=None
  self.commands=[
   ('Quick open','Ctrl+P',self.quick),('Jump to symbol','Ctrl+Alt+O',lambda:self.quick(True)),
   ('Go to line','Ctrl+G',self.jump),('Toggle line comments','Ctrl+/',self.comment),
   ('Toggle files','Ctrl+B',lambda:self.panel(self.side)),('Toggle console','Ctrl+`',lambda:self.panel(self.lower)),
   ('AI edit file','Ctrl+I',lambda:self.askAI('edit')),('AI fix from console','Ctrl+Shift+I',lambda:self.askAI('fix')),
   ('Toggle Luk AI','Ctrl+J',self.toggleAI),
   ('Run file','F5',self.launch),('Check syntax','F6',lambda:self.launch('check')),('Stop','Shift+F5',self.stop),
   ('New file','Ctrl+N',self.new),('Open file','Ctrl+O',self.pick),('Open folder','Ctrl+Shift+O',self.choosefolder),
   ('Save','Ctrl+S',self.save),('Save as','Ctrl+Shift+S',lambda:self.save(True)),('Close tab','Ctrl+W',lambda:self.closetab(self.tabs.currentIndex())),
   ('Find and replace','Ctrl+H',self.showReplace),('Find','Ctrl+F',self.showfind),('Toggle focus','Ctrl+Shift+F',self.focusmode),('Start REPL','Ctrl+R',lambda:self.launch('repl')),
   ('Bundle executable','Ctrl+Shift+B',self.build),('Larger text','Ctrl+=',lambda:self.scale(1)),('Smaller text','Ctrl+-',lambda:self.scale(-1)),
   ('Refresh explorer','Ctrl+Shift+R',self.refresh)]
  for _,key,fn in self.commands+[('','Ctrl+K',self.palette),('','Escape',self.hidefind)]:
   sc=QShortcut(QKeySequence(key),self);sc.activated.connect(fn)
  self.refresh();self.openfile(WORK/'welcome.luk' if (WORK/'welcome.luk').exists() else None)
 def toggleAI(self):
  panel=self.assistant
  if panel.isHidden():
   panel.show()
   if self.width()<1200:self.side.hide()
   self.body.setSizes([225,max(410,self.width()-635),410]);panel.prompt.setFocus()
  else:
   panel.hide()
   if self.width()<1200:self.side.show()
   self.ed().setFocus()
 def resizeEvent(self,event):
  super().resizeEvent(event)
  if not hasattr(self,'assistant'):return
  small=self.width()<1120
  if small and not self.assistant.isHidden() and not self.side.isHidden():
   self.side.hide();self.autoHidden=True
  elif not small and getattr(self,'autoHidden',False) and self.focusState is None:
   self.side.show();self.autoHidden=False
 def filterFiles(self,s):
  for i in range(self.tree.topLevelItemCount()):
   group=self.tree.topLevelItem(i)
   for j in range(group.childCount()):
    node=group.child(j);node.setHidden(s.lower() not in node.text(0).lower())
   if s:group.setExpanded(True)
 def focusmode(self):
  widgets=(self.side,self.lower,self.assistant)
  if self.focusState is None:
   self.focusState=[not x.isHidden() for x in widgets]
   for x in widgets:x.hide()
  else:
   for x,v in zip(widgets,self.focusState):x.setVisible(v)
   self.focusState=None
  self.ed().setFocus()
 def scale(self,n):
  z=min(10,max(-3,self.zoom+n))
  for i in range(self.tabs.count()):self.tabs.widget(i).zoomIn(z-self.zoom)
  self.zoom=z
 def replaceText(self,allMatches):
  e=self.ed();key=self.find.text();value=self.sub.text()
  if not key:return
  c=e.textCursor()
  if allMatches:
   c.beginEditBlock();c.movePosition(QTextCursor.Start)
   while True:
    m=e.document().find(key,c)
    if m.isNull():break
    m.insertText(value);c.setPosition(m.position())
   c.endEditBlock();e.setTextCursor(c)
  else:
   if c.selectedText().casefold()!=key.casefold():self.nextmatch();c=e.textCursor()
   if c.hasSelection():c.insertText(value);e.setTextCursor(c);self.nextmatch()
 def showReplace(self):
  self.showfind();self.replaceBox.show()
 def showfind(self):self.find.show();self.find.setFocus();self.find.selectAll()
 def hidefind(self):self.replaceBox.hide();self.find.hide();self.ed().suggest.hide();self.ed().setFocus()
 def nextmatch(self):
  e=self.ed()
  if not e.find(self.find.text()):e.moveCursor(QTextCursor.Start);e.find(self.find.text())
 def palette(self):
  d=QDialog(self);d.setWindowTitle('Luk IDE   /   Commands');d.resize(490,408);l=box(d,False,9,(15,15,15,15))
  q=QLineEdit();q.setPlaceholderText('Search commands…');ls=QListWidget();l.addWidget(q);l.addWidget(ls)
  def fill(s):
   ls.clear()
   for i,(name,k,_) in enumerate(self.commands):
    if s.lower() in name.lower():
     a=QListWidgetItem(name+'       '+k);a.setData(Qt.UserRole,i);ls.addItem(a)
   ls.setCurrentRow(0)
  def step(n):ls.setCurrentRow((ls.currentRow()+n)%max(1,ls.count()))
  for k,n in [('Down',1),('Up',-1)]:
   sc=QShortcut(QKeySequence(k),d);sc.activated.connect(lambda n=n:step(n))
  fill('');q.textChanged.connect(fill);q.returnPressed.connect(d.accept);ls.itemClicked.connect(lambda _:d.accept());q.setFocus()
  if d.exec() and ls.currentItem():self.commands[ls.currentItem().data(Qt.UserRole)][2]()
 def refresh(self):
  self.tree.clear()
  for directory,title in [(self.folder,self.folder.name or 'Workspace'),(ROOT/'examples','Examples')]:
   group=QTreeWidgetItem(self.tree,[title]);group.setIcon(0,icon('folder','#a3adba'));group.setForeground(0,QColor('#a4afc4'))
   for p in sorted(directory.glob('*.luk'),key=lambda x:(x.name!='welcome.luk',x.name)):
    if p.is_file() and not p.name.startswith('.'):
     node=QTreeWidgetItem(group,['  '+p.name]);node.setData(0,Qt.UserRole,str(p));node.setIcon(0,icon('code','#86cbb1' if directory==self.folder else '#828b98'))
   group.setExpanded(True)
  self.filterFiles(self.filter.text());self.status()
 def clicked(self,item,*_):
  p=item.data(0,Qt.UserRole)
  if p:self.openfile(Path(p))
  else:item.setExpanded(not item.isExpanded())
 def dialog(self,title,mode,initial,ext='luk'):
  d=QFileDialog(self,title);d.setOption(QFileDialog.DontUseNativeDialog);d.setSidebarUrls([QUrl.fromLocalFile(str(WORK)),QUrl.fromLocalFile(str(ROOT))])
  d.setDirectory(str(initial));d.setFileMode(mode)
  if mode!=QFileDialog.Directory:d.setNameFilter(f'{ext.upper()} files (*.{ext})')
  if mode==QFileDialog.AnyFile:d.setAcceptMode(QFileDialog.AcceptSave);d.setDefaultSuffix(ext)
  if d.exec():
   p=Path(d.selectedFiles()[0]).resolve()
   if p.drive.lower()==ROOT.drive.lower():return p
   QMessageBox.warning(self,'Luk IDE','Choose a location on '+ROOT.drive)
 def choosefolder(self):
  p=self.dialog('Open folder',QFileDialog.Directory,self.folder)
  if p:self.folder=p;self.refresh()
 def pick(self):
  p=self.dialog('Open a Luk file',QFileDialog.ExistingFile,self.folder)
  if p:self.openfile(p)
 def ed(self):return self.tabs.currentWidget()
 def status(self,*_):
  e=self.ed()
  if e is None:return
  self.assistant.contextLabel()
  self.where.setText('Luk    /    '+(e.path.parent.name if e.path else 'Unsaved')+'    /    '+e.title)
  c=e.textCursor();self.info.setText(f'Ln {c.blockNumber()+1}, Col {c.positionInBlock()+1}       •       Spaces  4       •       UTF-8       •       Luk')
  self.tabs.setTabText(self.tabs.currentIndex(),e.title+('  •' if e.document().isModified() else ''))
  self.tree.clearSelection()
  for item in self.tree.findItems('  '+e.title,Qt.MatchExactly|Qt.MatchRecursive):
   if item.data(0,Qt.UserRole)==str(e.path):item.setSelected(True)
 def new(self):self.openfile(None)
 def openfile(self,p):
  if p:
   p=p.resolve()
   if p.drive.lower()!=ROOT.drive.lower():return
   for i in range(self.tabs.count()):
    if self.tabs.widget(i).path==p:self.tabs.setCurrentIndex(i);return
  try:src=p.read_text(encoding='utf-8-sig') if p else ''
  except (OSError,UnicodeError) as err:QMessageBox.warning(self,'Open failed',str(err));return
  if not p:self.counter+=1
  e=Editor(p,src);e.title=p.name if p else f'Untitled-{self.counter}.luk';e.zoomIn(self.zoom)
  idx=self.tabs.addTab(e,icon('code','#8ef2c5'),e.title)
  self.tabs.setCurrentWidget(e);e.cursorPositionChanged.connect(self.status);e.document().modificationChanged.connect(self.status);e.setFocus()
 def save(self,choose=False):
  e=self.ed();p=self.dialog('Save Luk file',QFileDialog.AnyFile,self.folder) if choose or not e.path else e.path
  if not p:return False
  if any(self.tabs.widget(i)!=e and self.tabs.widget(i).path==p for i in range(self.tabs.count())):
   QMessageBox.warning(self,'Save','Already open in another tab.');return False
  try:
   if p==e.path and p.exists() and p.read_text(encoding='utf-8-sig')!=e.original:
    if QMessageBox.question(self,'File changed','Overwrite external changes?',QMessageBox.Yes|QMessageBox.No,QMessageBox.No)!=QMessageBox.Yes:return False
   f=QSaveFile(str(p));data=e.toPlainText().encode()
   if not f.open(QIODevice.WriteOnly) or f.write(data)!=len(data) or not f.commit():raise OSError(f.errorString())
  except (OSError,UnicodeError) as err:QMessageBox.warning(self,'Save failed',str(err));return False
  e.original=e.toPlainText();e.path=p;e.title=p.name;e.document().setModified(False);self.refresh();return True
 def confirm(self,i):
  e=self.tabs.widget(i)
  if not e.document().isModified():return True
  self.tabs.setCurrentIndex(i);r=QMessageBox.question(self,'Luk IDE','Save changes to '+e.title+'?',QMessageBox.Save|QMessageBox.Discard|QMessageBox.Cancel)
  return r==QMessageBox.Discard or (r==QMessageBox.Save and self.save())
 def closetab(self,i):
  if self.confirm(i):
   e=self.tabs.widget(i);self.tabs.removeTab(i);e.deleteLater()
   if not self.tabs.count():self.new()
 def closeEvent(self,event):
  if not all(self.confirm(i) for i in range(self.tabs.count())):event.ignore();return
  self.assistant.cancel()
  if self.proc:
   p=self.proc;self.stop();p.waitForFinished(2000)
  event.accept()
 def output(self):
  if self.proc and self.repl:self.stop()
  self.replbtn.setChecked(False);self.outbtn.setChecked(True)
 def build(self):
  if self.proc:return
  dest=self.dialog('Bundle into a new executable',QFileDialog.AnyFile,self.folder,'exe')
  if dest:
   if dest.exists():QMessageBox.warning(self,'Build','Choose a new file name.');return
   self.launch('build',dest)
 def launch(self,mode='run',dest=None):
  self.lower.show()
  if self.proc:
   self.replbtn.setChecked(self.repl);self.outbtn.setChecked(not self.repl)
   self.state.setText('Stop the active session first');self.input.setFocus();return
  e=self.ed();folder=e.path.parent if e.path else self.folder
  self.running_editor=e;self.checkedSource=e.toPlainText() if mode!='repl' else None;self.running_title=e.title;self.temp=None;self.repl=mode=='repl'
  self.console.clear();self.input.clear();self.stopped=False
  args=[mode]
  if not self.repl:
   p=e.path
   if not p or e.document().isModified():
    try:
     with tempfile.NamedTemporaryFile(mode='w',encoding='utf8',prefix='.luk-ide-',suffix='.luk',delete=False,dir=folder) as f:
      p=self.temp=Path(f.name);f.write(e.toPlainText())
    except OSError as err:self.console.setPlainText(str(err));return
   args.append(str(p))
   if dest:args+=['-o',str(dest)]
  self.replbtn.setChecked(self.repl);self.outbtn.setChecked(not self.repl)
  self.state.setStyleSheet("color:#a4afc4");self.state.setText({'run':'Running','check':'Checking','repl':'Interactive','build':'Building'}[mode])
  self.input.setVisible(mode in ('run','repl'))
  if not self.input.isHidden():self.input.setFocus()
  self.run.setText('■   Stop');self.run.setObjectName('stop');self.run.setStyleSheet('background:#ff949d;color:#30131d')
  p=self.proc=QProcess(self);p.setWorkingDirectory(str(folder));p.setProcessChannelMode(QProcess.MergedChannels)
  self.decoder=codecs.getincrementaldecoder('utf-8')('replace')
  self.starttime=time.monotonic();self.size=0
  p.readyReadStandardOutput.connect(self.read)
  p.finished.connect(self.finished)
  p.errorOccurred.connect(lambda err:self.finished(-1) if err==QProcess.FailedToStart else None)
  p.start(str(ROOT/'luk.exe'),args)
 def append(self,s):
  self.console.moveCursor(QTextCursor.End);self.console.insertPlainText(s);self.console.ensureCursorVisible()
 def read(self):
  if self.proc:
   data=bytes(self.proc.readAllStandardOutput());self.size+=len(data)
   if self.size>2_000_000:
    if not self.stopped:self.append('\nOutput limit reached (2 MB).');self.stop()
   else:self.append(self.decoder.decode(data).replace(str(self.temp) if self.temp else '\x00',self.running_title).replace('\r\n','\n'))
 def send(self):
  if self.proc:
   s=self.input.text()+'\n';self.append(s);self.input.clear();self.proc.write(s.encode())
 def stop(self):
  if self.proc:self.stopped=True;self.proc.kill()
 def finished(self,code,*_):
  if not self.proc:return
  self.read()
  if code==-1:self.append(self.proc.errorString())
  self.proc.deleteLater();self.proc=None
  if self.temp:
   try:self.temp.unlink(missing_ok=True)
   except OSError:pass
  self.input.hide();self.run.setText('▶   Run');self.run.setObjectName('run');self.run.setStyleSheet('background:#88f7c2;color:#10261e;font-weight:700;padding:8px 23px')
  self.state.setStyleSheet('color:'+('#88f7c2' if code==0 else '#ff949d'))
  self.state.setText(('Stopped' if self.stopped else '✓  Success' if not code else f'Exit {code}')+f'    {time.monotonic()-self.starttime:.2f}s')
  self.ed().setFocus()
if __name__=='__main__':
 win=Studio();win.show()
 if '--self-test' in sys.argv:
  app.processEvents();assert win.ed() and (ROOT/'luk.exe').exists()
  sys.exit(0)
 sys.exit(app.exec())



