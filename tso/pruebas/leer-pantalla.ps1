param($proc,$pulsar='',$max=120)
Add-Type -AssemblyName Accessibility
Add-Type -ReferencedAssemblies Accessibility @"
using System;using System.Runtime.InteropServices;using System.Text;using System.Collections.Generic;using Accessibility;
public class Q{public delegate bool E(IntPtr h,IntPtr p);[DllImport("user32.dll")]static extern bool EnumWindows(E e,IntPtr p);[DllImport("user32.dll")]static extern bool EnumChildWindows(IntPtr h,E e,IntPtr p);
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder s,int n);
[DllImport("oleacc.dll")]static extern int AccessibleObjectFromWindow(IntPtr h,uint id,ref Guid g,[MarshalAs(UnmanagedType.IUnknown)]out object o);
[DllImport("oleacc.dll")]static extern int AccessibleChildren(IAccessible a,int s,int n,[Out]object[] c,out int g);
public static List<IntPtr> Vistas(uint pid){var o=new List<IntPtr>();EnumWindows((h,p)=>{uint q;GetWindowThreadProcessId(h,out q);if(q==pid)EnumChildWindows(h,(c,x)=>{var s=new StringBuilder(99);GetClassName(c,s,99);if(s.ToString().StartsWith("FLUTTERVIEW"))o.Add(c);return true;},IntPtr.Zero);return true;},IntPtr.Zero);return o;}
static string N(IAccessible a,object id){try{return a.get_accName(id);}catch{return null;}}
static void R(IAccessible a,int d,List<string> o,string pulsar,int max){if(o.Count>max||d>40)return;int n=0;try{n=a.accChildCount;}catch{}
 var t=N(a,0);string rol="";try{rol=a.get_accRole(0).ToString();}catch{}string v="";try{v=a.get_accValue(0);}catch{}string st="";try{st=((int)a.get_accState(0)&0x10)!=0?" MARCADO":"";}catch{}
 if(!string.IsNullOrEmpty(t)||!string.IsNullOrEmpty(v)){o.Add(new string(' ',Math.Min(d,12))+rol+" | "+(t??"").Replace("\n"," / ")+(string.IsNullOrEmpty(v)?"":" = "+v)+st);
  if(pulsar!=""&&t==pulsar){try{a.accDoDefaultAction(0);o.Add(">>> pulsado "+t);return;}catch(Exception e){o.Add(">>> "+e.Message);}}}
 if(n<=0)return;var c=new object[n];int g;AccessibleChildren(a,0,n,c,out g);for(int i=0;i<g;i++){var k=c[i] as IAccessible;if(k!=null)R(k,d+1,o,pulsar,max);}}
public static List<string> Leer(IntPtr h,string pulsar,int max){var o=new List<string>();var g=new Guid("618736e0-3c3d-11cf-810c-00aa00389b71");object x;AccessibleObjectFromWindow(h,0xFFFFFFFC,ref g,out x);System.Threading.Thread.Sleep(900);AccessibleObjectFromWindow(h,0xFFFFFFFC,ref g,out x);var a=x as IAccessible;if(a==null){o.Add("sin acceso");return o;}R(a,0,o,pulsar,max);return o;}}
"@
[Console]::OutputEncoding=[Text.Encoding]::UTF8
foreach($p in Get-Process $proc -EA 0){foreach($h in [Q]::Vistas([uint32]$p.Id)){"## $($p.Id) vista $h";[Q]::Leer($h,$pulsar,$max)}}
