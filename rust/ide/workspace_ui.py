"""Shared controls for the Luk desktop workspace."""
from PySide6.QtWidgets import *
from PySide6.QtCore import *
from PySide6.QtGui import *
from PySide6.QtSvg import QSvgRenderer
from functools import lru_cache
PATHS={
'files':'M3 4H21V20H3Z M9 4V20',
'console':'M3 4H21V20H3Z M3 14H21',
'new':'M5 12H19 M12 5V19',
'folder':'M3 6H10L12 8H21V19H3Z M3 10H21',
'save':'M4 3H16L20 7V21H4Z M8 3V9H16V3 M8 21V14H16V21',
'file':'M6 3H14L19 8V21H6Z M14 3V8H19 M9 13H16 M9 16H14',
'code':'M7 7L2 12L7 17 M17 7L22 12L17 17 M14 4L10 20',
'search':'M17 10A7 7 0 1 0 3 10A7 7 0 1 0 17 10 M15 15L21 21',
'star':'M10 3C11 9 12 11 18 12C12 13 11 15 10 21C9 15 8 13 2 12C8 11 9 9 10 3Z M19 2V8 M16 5H22',
'expand':'M3 9V4H8 M16 4H21V9 M21 15V20H16 M8 20H3V15',
'clear':'M4 6H20 M9 6V3H15V6 M6 6L7 21H17L18 6 M10 10V17 M14 10V17',
'history':'M3 11A9 9 0 1 1 5 18 M3 5V11H9 M12 7V12L16 14',
'copy':'M9 9H21V21H9Z M5 15H3V3H15V5',
'close':'M6 6L18 18 M18 6L6 18',
'check':'M4 12L9 17L20 6',
'fix':'M5 19L17 7 M14 4L20 10 M4 4V10 M1 7H7 M17 15V21 M14 18H20',
'send':'M12 20V4 M5 11L12 4L19 11',
'refresh':'M4 11A8 8 0 1 1 6 17 M4 5V11H10',
'stop':'M6 6H18V18H6Z',
'diff':'M3 7H11 M7 3V11 M13 17H21 M4 20L20 4',
}
@lru_cache(None)
def icon(name,col='#b2b9c4'):
 svg=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="none" stroke="{col}" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" d="{PATHS[name]}"/></svg>'
 pix=QPixmap(64,64);pix.fill(Qt.transparent);p=QPainter(pix);QSvgRenderer(svg.encode()).render(p);p.end()
 return QIcon(pix)
def tool(name,tip,action,text='',col='#b2b9c4'):
 b=QPushButton(text);b.setObjectName('icon');b.setIcon(icon(name,col));b.setIconSize(QSize(17,17))
 if not text:b.setFixedSize(30,30)
 b.setToolTip(tip);b.setAccessibleName(tip);b.setCursor(Qt.PointingHandCursor);b.clicked.connect(lambda:action());return b
STYLE="""
QWidget {background:#101216;color:#e6e9ed;font:10pt Inter}
QWidget#top,QWidget#status,QWidget#side,QTreeWidget {background:#15171b}
QWidget#top {border-bottom:1px solid #292c32}
QWidget#status {border-top:1px solid #292c32}
QLabel,QCheckBox,QPushButton {background:transparent;border:none}
QLabel#brand {font:600 13pt Inter}
QLabel#dim {font:9pt Inter;color:#969eac}
QLabel#section {font:600 10pt Inter;color:#c3cad4}
QLabel#headline {font:600 16pt Inter;color:#f2f4f7}
QPushButton {padding:7px 11px;color:#cdd1da;border-radius:7px}
QPushButton#icon {padding:5px}
QPushButton:hover,QPushButton#icon:hover,QMenu::item:selected {background:#272b32;color:white}
QPushButton:disabled {color:#68707c;background:transparent}
QPushButton#check,QPushButton#search,QLineEdit {background:#1b1e23;border:1px solid #30343c;border-radius:8px;padding:7px 10px}
QPushButton#search {color:#afb6c1;text-align:left}
QPushButton#run,QPushButton#send {background:#8ef2c5;color:#0a251b;border-radius:8px;padding:8px 17px;font-weight:600}
QPushButton#send {padding:5px}
QPushButton#run:hover,QPushButton#send:hover {background:#b5ffdf}
QPushButton#check:hover,QPushButton#search:hover,QLineEdit:focus {border-color:#598173}
QTreeWidget::item {height:31px;border-radius:6px}
QTreeWidget::item:selected,QListWidget::item:selected {background:#233832;color:#bbf6db}
QTreeWidget::item:hover {background:#23282c}
QTabBar::tab {padding:12px 16px;color:#949ca9;border-bottom:2px solid transparent}
QTabBar::tab:selected,QPushButton:checked {background:#13171a;color:#e2f6ed;border-bottom:2px solid #84dfb8}
QPlainTextEdit {background:#101216;selection-background-color:#345048;font:14pt 'JetBrains Mono'}
QPlainTextEdit#terminal {font:11pt 'JetBrains Mono'}
QSplitter::handle {background:#292c31}
QScrollBar {background:transparent;width:8px;height:8px}
QScrollBar::handle {background:#373a42;border-radius:4px}
QFrame#compose {background:#1d2026;border:1px solid #39434a;border-radius:14px}
QPlainTextEdit#prompt {background:transparent;font:11pt Inter;padding:5px}
QPlainTextEdit#draft {background:#101216;border:1px solid #2e333a;border-radius:10px;font:10pt 'JetBrains Mono'}
QComboBox {background:#282d34;border-radius:6px;color:#dbe2ec;padding:6px 9px;font:9pt Inter}
QComboBox::drop-down {border:none;width:16px}
QMenu,QListWidget {background:#191d22;padding:5px}
QMenu::item {padding:8px 16px}
QPushButton#idea {text-align:left;padding:10px 9px;color:#c4cbd6;font:10pt Inter}
QPushButton#idea:hover {background:#24292e}
QCheckBox {font:9pt Inter;color:#adb5c0}
"""
class WorkTools:
 def quick(self,symbols=False):
  d=QDialog(self);d.setWindowTitle('Jump to symbol' if symbols else 'Quick open');d.resize(505,410)
  lay=QVBoxLayout(d);query=QLineEdit();query.setPlaceholderText(d.windowTitle());ls=QListWidget()
  lay.addWidget(query);lay.addWidget(ls)
  if symbols:
   import re
   choices=[(f'{m[1]}     ·    line {i}',i) for i,line in enumerate(self.ed().toPlainText().splitlines(),1) if (m:=re.match(r'^\s*(?:(?:kaam|function|def|varg|class)\s+(\w+))',line))]
  else:
   choices=[(a.text(0).strip()+'     ·    '+a.parent().text(0),a.data(0,Qt.UserRole)) for a in self.tree.findItems('',Qt.MatchContains|Qt.MatchRecursive) if a.parent()]
  def fill(s):
   ls.clear()
   for j,(name,val) in enumerate(choices):
    if s.casefold() in name.casefold():
     item=QListWidgetItem(name);item.setData(Qt.UserRole,j);ls.addItem(item)
   ls.setCurrentRow(0)
  def step(n):ls.setCurrentRow((ls.currentRow()+n)%max(1,ls.count()))
  for key,n in [('Down',1),('Up',-1)]:
   sc=QShortcut(QKeySequence(key),d);sc.activated.connect(lambda n=n:step(n))
  query.textChanged.connect(fill);query.returnPressed.connect(d.accept);ls.itemClicked.connect(lambda *_:d.accept());fill('')
  if d.exec() and ls.currentItem():
   val=choices[ls.currentItem().data(Qt.UserRole)][1]
   if symbols:self.jump(val)
   else:
    from pathlib import Path
    self.openfile(Path(val))
  d.deleteLater()
 def jump(self,n=None):
  e=self.ed()
  if n is None:
   n,ok=QInputDialog.getInt(self,'Go to line','Line number',e.textCursor().blockNumber()+1,1,e.blockCount())
   if not ok:return
  e.setTextCursor(QTextCursor(e.document().findBlockByNumber(n-1)));e.centerCursor();e.setFocus()
 def comment(self):
  e=self.ed();c=e.textCursor();doc=e.document();first=doc.findBlock(c.selectionStart()).blockNumber()
  last=doc.findBlock(max(c.selectionStart(),c.selectionEnd()-1)).blockNumber()
  lines=[doc.findBlockByNumber(i) for i in range(first,last+1)]
  undo=all(b.text().lstrip().startswith('#') for b in lines if b.text().strip())
  c.beginEditBlock()
  for b in reversed(lines):
   t=b.text();s=t.lstrip()
   if not s:continue
   c.setPosition(b.position()+len(t)-len(s))
   if undo:
    c.deleteChar()
    if s.startswith('# '):c.deleteChar()
   else:c.insertText('# ')
  c.endEditBlock()
 def panel(self,w):
  if w.isHidden():w.show()
  else:w.hide()
 def askAI(self,action):
  if self.assistant.isHidden():self.toggleAI()
  self.assistant.prepare(action)

