import sys,pathlib,time
sys.stdout.reconfigure(encoding='utf8')
sys.path.insert(0,str(pathlib.Path(__file__).parent))
from studio import *
from PySide6.QtTest import QTest
w=Studio();w.show();w.activateWindow();app.processEvents()
def wait():
 end=time.monotonic()+120
 while a.child and time.monotonic()<end:app.processEvents();time.sleep(.02)
 assert not a.child
 app.processEvents();print(a.status.text(),a.preview.toPlainText()[:400],flush=True)
a=w.assistant
w.filter.setText('mentor');assert not w.tree.topLevelItem(1).child(15).isHidden() or any('mentor' in w.tree.topLevelItem(1).child(i).text(0) and not w.tree.topLevelItem(1).child(i).isHidden() for i in range(w.tree.topLevelItem(1).childCount()))
w.filter.clear();w.focusmode();w.focusmode();assert not a.isHidden()
w.resize(980,640);app.processEvents();assert w.side.isHidden()
w.resize(1440,860);app.processEvents();assert not w.side.isHidden()
w.new();e=w.ed();e.insertPlainText('x = 5\nbolo x\nbolo x');w.jump(2);assert e.textCursor().blockNumber()==1
w.comment();assert '# bolo' in e.toPlainText();e.undo()
w.showReplace();w.find.setText('bolo');w.sub.setText('dikhao');w.replaceText(True);assert e.toPlainText().count('dikhao')==2
e.undo();w.hidefind()
w.askAI('edit');assert a.mode.currentIndex()==1
a.prepare('new');a.prompt.setPlainText('Print the squares of the numbers from 1 through 5 using a loop.')
a.prompt.setFocus();app.processEvents();QTest.keyClick(a.prompt,Qt.Key_Return,Qt.ControlModifier);wait()
assert a.open.isEnabled() and len(a.history)==1
a.prompt.setPlainText('Use a loop from 1 through 3 instead.');a.generate();wait()
assert a.open.isEnabled() and len(a.history)==2 and 'input(' not in a.preview.toPlainText()
a.apply(False);assert w.ed()!=e
a.restore(*a.history[0]);a.check();assert a.open.isEnabled()
w.tabs.setCurrentWidget(e);w.jump(2)
cur=e.textCursor();cur.select(QTextCursor.LineUnderCursor);e.setTextCursor(cur)
w.askAI('edit');assert a.mode.currentIndex()==4
a.prompt.setPlainText('Print x multiplied by 2.');a.generate();wait()
assert a.applyBtn.isEnabled() and '2' in a.preview.toPlainText()
assert a.preview.toPlainText().startswith('x = 5\n') and a.preview.toPlainText().endswith('\nbolo x')
QTimer.singleShot(150,lambda:app.activeModalWidget().reject());a.diff()
a.apply(True);assert '2' in e.toPlainText();e.undo();assert e.toPlainText()=='x = 5\nbolo x\nbolo x'
w.launch('check')
while w.proc:app.processEvents()
w.askAI('fix');assert a.useOutput.isChecked()
e.selectAll();e.insertPlainText('x = 7\ndikhao(x * 2')
w.launch('check')
while w.proc:app.processEvents()
w.askAI('fix');a.generate();wait()
assert a.applyBtn.isEnabled() and 'x * 2)' in a.preview.toPlainText()
a.clearThread();assert a.stack.currentIndex()==0
while w.tabs.count()>1:
 w.tabs.widget(1).document().setModified(False);w.closetab(1)
w.tabs.setCurrentIndex(0);w.launch()
while w.proc:app.processEvents()
app.processEvents();w.grab().save(str(HERE/'workspace.png'))
print('PASS')
