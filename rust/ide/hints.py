"""Local completions. No editor text leaves this process."""
import re
from PySide6.QtGui import QPainter,QColor
from PySide6.QtCore import Qt
from PySide6.QtWidgets import QLabel
SNIPS={
 'phir':'phir chuno(passed) phir ausat',
 'likho':'likho - Namaste {naam}!',
 'naam':'naam <- Asha',
 'suno':'suno - Aapka naam? -> naam',
 'kaam':'kaam jodo lo a, b\n    wapas a + b',
 'agar':'agar score >= 40 toh\n    likho - Pass\nwarna\n    likho - Try again',
 'har':'har naam mein dost\n    likho - Namaste {naam}',
 'jabtak':'jabtak n > 0\n    bolo n\n    n -= 1',
 'dohrao':'dohrao 3\n    likho - Namaste!',
 'koshish':'koshish\n    bolo 1 / 0\npakdo problem\n    bolo problem',
 'llm':'llm("local", "Give a short answer.")',
 'sahayak':'sahayak("demo", "Help the user.")',
 'dikhao':'dikhao("Namaste")','bolo':'bolo - Namaste!',
 'varg':'varg Student(naam, score):\n    kaam passed(self):\n        wapas self.score >= 40',
 'maan':'maan lo score = 90','wapas':'wapas result','rakh':'rakh naam = "Asha"',
 'function':'function add(a, b):\n    return a + b','if':'if score >= 40:\n    print("Pass")',
 'for':'for item in items:\n    print(item)','while':'while n > 0:\n    print(n)\n    n -= 1',
 'const':'const limit = 100','return':'return result',
}
for spec in ('badlo(items, fn)','chuno(items, fn)','sameto(items, fn, initial)','map(items, fn)','reduce(items, fn, initial)','filter(items, fn)','any(items, fn)','all(items, fn)','prompt(bot, question)','pucho(bot, question)','ask(bot, question)','agent("demo", "Help the user.")','input("Name? ")','from_json(data)','to_json(value)','slice(items, start, end)','zip(left, right)','range(start, end)','clamp(value, low, high)','replace(message, old, new)','join(items, ", ")','split(message, ",")','pow(base, exponent)','array(size, value)','linkedlist()','queue()','stack()','tree()','heap()','graph()','print(value)','read_file("notes.txt")','write_file("notes.txt", message)','spawn("task", value)','await(job)'):
 SNIPS[spec.split('(')[0]]=spec
for names,arg in [('sum mean median variance stdev ausat sorted reversed enumerate frequencies flatten len min max','items'),('upper lower trim words','message'),('text shabd number sankhya int bool type abs sqrt floor ceil round log sin cos tan','value')]:
 for name in names.split():SNIPS[name]=name+'('+arg+')'
def block(line):
 s=line.strip()
 return s.endswith(':') or bool(re.match(r'^(?:agar |kaam |har |jabtak |jab tak |dohrao |pakdo |koshish$|warna$|nahi toh$|\w+ baar$)',s) and ':' not in s)
class Suggestions:
 def __init__(self,edit):
  self.ed=edit;self.index=0;self.hint='';self.choices=[];self.skip=False
  self.tip=QLabel(edit.viewport());self.tip.setAttribute(Qt.WA_TransparentForMouseEvents)
  self.tip.setStyleSheet('background:#192831;color:#a2f6d4;border:1px solid #34574f;border-radius:6px;padding:7px;font:10pt "JetBrains Mono"')
  self.tip.hide()
  edit.textChanged.connect(self.refresh);edit.cursorPositionChanged.connect(self.refresh)
  edit.verticalScrollBar().valueChanged.connect(self.hide);edit.horizontalScrollBar().valueChanged.connect(self.hide)
 def hide(self,*_):
  self.hint='';self.tip.hide();self.choices=[];self.ed.viewport().update()
 def refresh(self,manual=False):
  self.hide()
  if self.skip:return
  e=self.ed;c=e.textCursor()
  if c.hasSelection() or not e.hasFocus():return
  left=c.block().text() if c.atBlockEnd() else c.block().text().encode('utf-16-le')[:c.positionInBlock()*2].decode('utf-16-le','ignore')
  if left.lstrip().startswith('#') or left.count('"')%2 or left.count("'")%2:return
  src=e.toPlainText()[:120000]
  opts={}
  for n in re.findall(r'(?m)^\s*(?:(?:maan lo|rakh|let|const|int|list|array|string|var|sthir|har)\s+)?([A-Za-z_]\w*)\s*(?:<-|=(?!=)| mein )',src)+re.findall(r'->\s*(\w+)',src):
   opts[n]=n
  for name,params in re.findall(r'(?m)^\s*(?:kaam|function|def)\s+(\w+)(?:\s+lo\s+|\()([^):\n]*)',src):
   opts[name]=name+'('+params.strip()+')'
   for p in params.split(','):
    if p.strip():opts[p.strip()]=p.strip()
  opts={**opts,**{k:v for k,v in SNIPS.items() if k not in opts}}
  m=re.search(r'(\w+)$',left);p=m[1] if m else ''
  call=re.search(r'(\w+)\([^()]*$',left)
  if (manual or len(p)>=2) and c.atBlockEnd():
   self.choices=[(k,v) for k,v in opts.items() if k.startswith(p) and v!=p]
  self.prefix=p;self.index=0
  if self.choices:self.show()
  elif call and call[1] in opts:self.position(opts[call[1]])
 def position(self,s):
  r=self.ed.cursorRect();t=self.tip;t.setTextFormat(Qt.PlainText);t.setText(s);t.adjustSize()
  t.setMaximumWidth(max(100,self.ed.viewport().width()-10))
  y=r.bottom()+6
  if y+t.height()>self.ed.viewport().height():y=max(0,r.top()-t.height()-5)
  t.move(max(4,min(r.left(),self.ed.viewport().width()-t.width()-6)),y);t.show()
 def show(self):
  name,code=self.choices[self.index];self.hint=code[len(self.prefix):]
  self.position(code+'\n'+str(self.index+1)+' / '+str(len(self.choices))+'    ↑ ↓    Tab to insert    Esc')
  self.ed.viewport().update()
 def paint(self):
  if self.hint and self.ed.hasFocus():
   e=self.ed;r=e.cursorRect();p=QPainter(e.viewport());p.setPen(QColor('#73998c'));p.setFont(e.font())
   p.drawText(r.x()+1,r.y()+e.fontMetrics().ascent(),self.hint.split('\n')[0]);p.end()
 def key(self,event):
  k=event.key()
  if k==Qt.Key_Space and event.modifiers()&Qt.ControlModifier:self.refresh(True);return True
  if not self.choices:return False
  if k in (Qt.Key_Down,Qt.Key_Up):
   self.index=(self.index+(1 if k==Qt.Key_Down else -1))%len(self.choices);self.show();return True
  if k==Qt.Key_Tab:
   prefix=re.match(' *',self.ed.textCursor().block().text())[0]
   self.skip=True;self.ed.insertPlainText(self.hint.replace('\n','\n'+prefix));self.skip=False
   self.hide();return True
  if k==Qt.Key_Escape:self.hide();return True
  return False

