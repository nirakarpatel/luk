param([switch]$SelfTest)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[Windows.Forms.Application]::EnableVisualStyles()
$script:runtime=Join-Path $PSScriptRoot 'luk.exe'
$script:file=$null
$script:dirty=$false
$script:job=$null
$script:form=New-Object Windows.Forms.Form
$form.Text='Luk Studio'
$form.Size=New-Object Drawing.Size(1080,760)
$form.MinimumSize=New-Object Drawing.Size(780,550)
$form.StartPosition='CenterScreen'
$form.BackColor=[Drawing.Color]::FromArgb(17,21,33)
$form.ForeColor=[Drawing.Color]::White
$form.Font=New-Object Drawing.Font('Segoe UI',10)
$form.KeyPreview=$true
$bar=New-Object Windows.Forms.FlowLayoutPanel
$bar.Dock='Top';$bar.Height=65;$bar.Padding=New-Object Windows.Forms.Padding(12,10,0,0)
$logo=New-Object Windows.Forms.Label
$logo.Text='LUK   /   STUDIO';$logo.Width=160;$logo.Height=38;$logo.TextAlign='MiddleLeft'
$logo.ForeColor=[Drawing.Color]::FromArgb(132,219,255)
$bar.Controls.Add($logo)
$split=New-Object Windows.Forms.SplitContainer
$split.Dock='Fill';$split.Orientation='Horizontal';$split.Height=610;$split.SplitterDistance=420;$split.SplitterWidth=8
function New-LukPane($size){
 $pane=New-Object Windows.Forms.RichTextBox
 $pane.Dock='Fill';$pane.BackColor=[Drawing.Color]::FromArgb(24,30,46)
 $pane.ForeColor=[Drawing.Color]::FromArgb(225,232,251)
 $pane.Font=New-Object Drawing.Font('Consolas',$size)
 $pane.BorderStyle='None';$pane.WordWrap=$false;$pane.DetectUrls=$false;$pane.AcceptsTab=$true
 return $pane
}
$editor=New-LukPane 14
$output=New-LukPane 12
$output.ReadOnly=$true;$output.ForeColor=[Drawing.Color]::FromArgb(128,237,199)
$output.Text="F5   Run       F6   Check       Ctrl+S   Save       Ctrl+O   Open"
$split.Panel1.Controls.Add($editor);$split.Panel2.Controls.Add($output)
$footer=New-Object Windows.Forms.Label
$footer.Dock='Bottom';$footer.Height=36;$footer.TextAlign='MiddleLeft'
$form.Controls.Add($split);$form.Controls.Add($bar);$form.Controls.Add($footer)
function Update-LukStatus{
 $row=$editor.GetLineFromCharIndex($editor.SelectionStart)+1
 $name=if($script:file){$script:file}else{'Untitled.luk'}
 $flag=if($script:dirty){'*'}else{''}
 $footer.Text="    $name$flag     |     Line $row     |     UTF-8"
}
function Save-LukFile([bool]$Choose=$false){
 $dest=$script:file
 if(!$dest -or $Choose){
 $dlg=New-Object Windows.Forms.SaveFileDialog
 $dlg.Filter='Luk scripts (*.luk)|*.luk';$dlg.InitialDirectory=$PSScriptRoot
 if($dlg.ShowDialog() -ne 'OK'){return $false};$dest=$dlg.FileName
 }
 try{[IO.File]::WriteAllText($dest,$editor.Text,[Text.UTF8Encoding]::new($false))
 $script:file=$dest;$script:dirty=$false;Update-LukStatus;return $true
 }catch{$output.Text=$_.Exception.Message;return $false}
}
function Confirm-LukChange{
 if(!$script:dirty){return $true}
 $r=[Windows.Forms.MessageBox]::Show('Save changes before continuing?','Luk Studio','YesNoCancel')
 if($r -eq 'Yes'){return Save-LukFile}
 return $r -eq 'No'
}
function Open-LukFile{
 if(!(Confirm-LukChange)){return}
 $dlg=New-Object Windows.Forms.OpenFileDialog
 $dlg.Filter='Luk scripts (*.luk)|*.luk';$dlg.InitialDirectory=(Join-Path $PSScriptRoot examples)
 if($dlg.ShowDialog() -eq 'OK'){
 try{$editor.Text=[IO.File]::ReadAllText($dlg.FileName);$script:file=$dlg.FileName;$script:dirty=$false;Update-LukStatus}
 catch{$output.Text=$_.Exception.Message}
 }
}
$timer=New-Object Windows.Forms.Timer
$timer.Interval=100
function Invoke-LukAction($verb){
 if($script:job){return}
 if(($script:dirty -or !$script:file) -and !(Save-LukFile)){return}
 try{
 $si=New-Object Diagnostics.ProcessStartInfo
 $si.FileName=$script:runtime;$si.Arguments=$verb+' "'+$script:file+'"'
 $si.WorkingDirectory=[IO.Path]::GetDirectoryName($script:file)
 $si.UseShellExecute=$false;$si.CreateNoWindow=$true
 $si.RedirectStandardInput=$true;$si.RedirectStandardOutput=$true;$si.RedirectStandardError=$true
 $si.StandardOutputEncoding=[Text.Encoding]::UTF8;$si.StandardErrorEncoding=[Text.Encoding]::UTF8
 $script:job=[Diagnostics.Process]::Start($si)
 $script:job.StandardInput.Close()
 $script:outTask=$script:job.StandardOutput.ReadToEndAsync()
 $script:errTask=$script:job.StandardError.ReadToEndAsync()
 $output.Text='Working...';$timer.Start()
 }catch{$script:job=$null;$output.Text=$_.Exception.Message}
}
function Read-LukResult{
 if($script:job -and $script:job.HasExited){
 $timer.Stop()
 $output.Text=$script:outTask.Result+$script:errTask.Result
 if(!$output.Text){$output.Text='Finished.'}
 $script:job.Dispose();$script:job=$null
 }
}
$timer.Add_Tick({Read-LukResult})
function Add-LukAction($label,$code){
 $b=New-Object Windows.Forms.Button
 $b.Text=$label;$b.Width=90;$b.Height=38;$b.FlatStyle='Flat';$b.FlatAppearance.BorderSize=0
 $b.BackColor=if($label -eq 'Run') {[Drawing.Color]::FromArgb(55,100,234)}else{[Drawing.Color]::FromArgb(42,52,75)}
 $b.Add_Click($code);$bar.Controls.Add($b)
}
Add-LukAction 'New' {if(Confirm-LukChange){$editor.Clear();$script:file=$null;$script:dirty=$false;Update-LukStatus}}
Add-LukAction 'Open' {Open-LukFile}
Add-LukAction 'Save' {[void](Save-LukFile)}
Add-LukAction 'Save As' {[void](Save-LukFile $true)}
Add-LukAction 'Check' {Invoke-LukAction check}
Add-LukAction 'Run' {Invoke-LukAction run}
Add-LukAction 'Stop' {if($script:job -and !$script:job.HasExited){$script:job.Kill()}}
$editor.Text="bolo - Namaste, duniya!"+[Environment]::NewLine+'print(tiny("what is luk"))'
$editor.Add_TextChanged({$script:dirty=$true;Update-LukStatus})
$editor.Add_SelectionChanged({Update-LukStatus})
$form.Add_KeyDown({
 if($_.KeyCode -eq 'F5'){$_.SuppressKeyPress=$true;Invoke-LukAction run}
 elseif($_.KeyCode -eq 'F6'){$_.SuppressKeyPress=$true;Invoke-LukAction check}
 elseif($_.Control -and $_.KeyCode -eq 'S'){$_.SuppressKeyPress=$true;[void](Save-LukFile)}
 elseif($_.Control -and $_.KeyCode -eq 'O'){$_.SuppressKeyPress=$true;Open-LukFile}
 elseif($_.KeyCode -eq 'Tab' -and $editor.Focused){$_.SuppressKeyPress=$true;$editor.SelectedText='    '}
})
$form.Add_FormClosing({
 if(!(Confirm-LukChange)){$_.Cancel=$true;return}
 if($script:job -and !$script:job.HasExited){$script:job.Kill()}
})
Update-LukStatus
if($SelfTest){
 $script:file=Join-Path $PSScriptRoot 'examples\offline.luk'
 $editor.Text=[IO.File]::ReadAllText($script:file);$script:dirty=$false
 foreach($mode in 'check','run'){
 Invoke-LukAction $mode
 if(!$script:job -or !$script:job.WaitForExit(10000)){throw "Studio failed: $($output.Text)"}
 Read-LukResult
 if($output.Text -notmatch 'Syntax OK|programming language'){throw $output.Text}
 $output.Text
 }
}else{[void]$form.ShowDialog()}
$timer.Dispose();$form.Dispose()
