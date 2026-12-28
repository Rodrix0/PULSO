param([ValidateRange(10,3600)][int]$Segundos=600,[switch]$SoloBase,[switch]$Prolongado,[switch]$Perfiles,
      [ValidateSet('Equilibrado','Ahorro','Rendimiento','Personalizado')][string[]]$SoloPerfil)
$ErrorActionPreference="Stop"
$root=Split-Path -Parent $PSScriptRoot
$binary=Join-Path $root 'target\release\pulso.exe'
if (!(Test-Path -LiteralPath $binary -PathType Leaf)){throw 'Compila PULSO en modo release antes de medir.'}
$dir=Join-Path $root ("mediciones\Reposo-"+(Get-Date -Format 'yyyyMMdd-HHmmss'))
$profileDir=Join-Path $root (".tools\reposo-"+[guid]::NewGuid())
if(Get-Process -Name pulso -ErrorAction SilentlyContinue){throw "PULSO ya esta abierto."}
$null=New-Item -ItemType Directory -Path $dir,$profileDir
if (-not ('Reposo' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Text;
using System.IO;
using System.Globalization;
using System.Threading;
public static class Reposo {
  [StructLayout(LayoutKind.Sequential)]
  struct Memory {public uint size,load; public ulong total,avail,page,freePage,virt,freeVirt,extended;}
  [StructLayout(LayoutKind.Sequential)]
  struct Input {public uint size,last;}
  [StructLayout(LayoutKind.Sequential)]
  struct Power {public byte ac,flags,percent,saver; public uint left,full;}
  [StructLayout(LayoutKind.Sequential)]
  struct Battery {public byte online,present,charging,discharging; public uint padding,full,remaining;public int rate;public uint time,alert1,alert2;}
  [DllImport("kernel32.dll")] static extern bool GetSystemPowerStatus(out Power power);
  [DllImport("powrprof.dll")] static extern int CallNtPowerInformation(int level,IntPtr input,int n,out Battery output,int size);
  [DllImport("user32.dll")] static extern uint GetGuiResources(IntPtr p,uint flags);
  [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long i,out long k,out long u);
  [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref Memory m);
  [DllImport("kernel32.dll")] static extern uint SetThreadExecutionState(uint flags);
  [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref Input data);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string t);
  [DllImport("user32.dll")] static extern IntPtr GetDlgItem(IntPtr h,int id);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,StringBuilder l,uint f,uint t,out IntPtr result);
  [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,string title);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr result);
  static void Request(IntPtr w,uint message,int id){
    IntPtr r;
    if(w==IntPtr.Zero || SendMessageTimeout(w,message,(IntPtr)id,IntPtr.Zero,2,3000,out r)==IntPtr.Zero)
      throw new Exception("Fallo del control de prueba");
  }
  public static void Select(int pid,int index) {
    var w=Window(pid);
    Request(w,273,15);
    Request(GetDlgItem(w,40),390,index);
    Request(w,273,20);
    Verify(pid);
  }
  static bool live=false;
  public static void Real(int pid,string profile){
    var owner=Window(pid);
    if(owner==IntPtr.Zero || !PostMessageW(owner,273,(IntPtr)23,IntPtr.Zero))throw new Exception("No se encontro la ventana");
    for(int i=0;i<50;i++){
      Thread.Sleep(100);
      var d=FindWindow("#32770","PULSO");uint id;
      if(d==IntPtr.Zero || GetWindowThreadProcessId(d,out id)==0 || id!=pid)continue;
      // Solo confirmar el mensaje del perfil esperado en la instancia aislada.
      var child=IntPtr.Zero;
      while((child=FindWindowEx(d,child,"Static",null))!=IntPtr.Zero){
        IntPtr r;var text=new StringBuilder(512);
        if(SendMessageTimeout(child,13,(IntPtr)512,text,2,1000,out r)!=IntPtr.Zero &&
           text.ToString().Contains("Activar el modo real con el perfil "+profile+"?")){
           Request(GetDlgItem(d,6),245,0);
           Thread.Sleep(500);
           live=true;
           Verify(pid);return;
        }
      }
    }
    throw new Exception("No se pudo comprobar el dialogo de la instancia aislada.");
  }
  public static void Simulate(int pid){
    if(live){Request(Window(pid),273,23);live=false;}
    Verify(pid);
  }
  public static bool StayAwake(bool active) {return SetThreadExecutionState(active?0x80000001u:0x80000000u)!=0;}
  static uint Last(){
    var d=new Input{size=8}; if(!GetLastInputInfo(ref d))throw new Exception("GetLastInputInfo");return d.last;
  }
  public static double Idle(){return unchecked((uint)Environment.TickCount-Last())/1000.0;}
  public static IntPtr Window(int pid){
    var h=FindWindow("PulsoDesktopPhase1","PULSO");uint owner;
    GetWindowThreadProcessId(h,out owner);return owner==pid?h:IntPtr.Zero;
  }
  static string Caption(IntPtr h,int id){
    IntPtr result;var buf=new StringBuilder(128);
    if(SendMessageTimeout(GetDlgItem(h,id),13,(IntPtr)128,buf,2,2000,out result)==IntPtr.Zero)throw new Exception("Sin respuesta de PULSO");
    return buf.ToString();
  }
  public static void Verify(int pid){
    var h=Window(pid);
    if(h==IntPtr.Zero || IsWindowVisible(h) || !Caption(h,23).StartsWith(live?"Volver a simulaci":"Activar modo real") || Caption(h,22)!="Pausar")
       throw new Exception("PULSO no esta en el modo esperado en bandeja.");
  }
  public static void Exit(int pid){
    var d=FindWindow("#32770","PULSO");uint p;
    if(d!=IntPtr.Zero && GetWindowThreadProcessId(d,out p)!=0 && p==pid){
      PostMessageW(d,273,(IntPtr)7,IntPtr.Zero);
      Thread.Sleep(300);
    }
    var h=Window(pid); if(h!=IntPtr.Zero)PostMessageW(h,273,(IntPtr)24,IntPtr.Zero);
  }
  public static void Run(string path,int seconds,Process p){
    var m=new Memory{size=(uint)Marshal.SizeOf(typeof(Memory))};
    int cpus=Environment.ProcessorCount;
    long idle,k,u;
    if(!GetSystemTimes(out idle,out k,out u))throw new Exception("GetSystemTimes");
    long prevTotal=k+u,prevIdle=idle;
    double lastTime=0,cpu0=p==null?0:p.TotalProcessorTime.TotalSeconds,prevCpu=cpu0;
    uint input=Last(); int events=0;
    var inv=CultureInfo.InvariantCulture;
    using(var f=new StreamWriter(path,false,Encoding.UTF8)){
      f.WriteLine("Segundos,Intervalo_s,CPU_Windows_pct,RAM_Windows_pct,Disponible_MiB,Total_MiB,Actividad,Inactividad_s,PULSO_CPU_pct,PULSO_CPU_total_s,PULSO_WS_bytes,PULSO_Privada_bytes,Handles,GDI,USER,AC,Bateria_pct,AhorroWindows,Descarga_mW");
      var timer=Stopwatch.StartNew();
      for(int target=2; target<=seconds+1; target+=2){
        double left=Math.Min(target,seconds)-timer.Elapsed.TotalSeconds;
        if(left>0)Thread.Sleep((int)Math.Ceiling(1000*left));
        if(!GetSystemTimes(out idle,out k,out u)||!GlobalMemoryStatusEx(ref m))throw new Exception("Contadores de Windows");
        double t=timer.Elapsed.TotalSeconds,dt=t-lastTime;
        if(dt>6 || dt<=0 || k+u<=prevTotal)throw new Exception("Medicion interrumpida.");
        double system=100*(1.0-(double)(idle-prevIdle)/(k+u-prevTotal));
        uint current=Last();int change=current!=input?1:0;events+=change;input=current;
        string app=",,,,,,";
        if(p!=null){
          p.Refresh();if(p.HasExited || IsWindowVisible(Window(p.Id)))throw new Exception("PULSO cerrado o visible.");
          double cpu=p.TotalProcessorTime.TotalSeconds;
          app=string.Format(inv,"{0:F8},{1:F8},{2},{3}",100*(cpu-prevCpu)/dt/cpus,cpu-cpu0,p.WorkingSet64,p.PrivateMemorySize64);
          app+=string.Format(inv,",{0},{1},{2}",p.HandleCount,GetGuiResources(p.Handle,0),GetGuiResources(p.Handle,1));
          prevCpu=cpu;
        }
        Power power;Battery b;
        if(!GetSystemPowerStatus(out power))throw new Exception("Fuente desconocida");
        if(power.ac==0 && power.percent<=20)throw new Exception("Reserva de bateria");
        string discharge="";
        if(power.ac==0 && CallNtPowerInformation(5,IntPtr.Zero,0,out b,Marshal.SizeOf(typeof(Battery)))==0 && b.online==0 && b.discharging!=0 && b.charging==0 && b.rate < -1 && b.rate>Int32.MinValue)discharge=(-b.rate).ToString(inv);
        f.WriteLine(string.Format(inv,"{0:F6},{1:F6},{2:F6},{3:F6},{4:F4},{5:F4},{6},{7:F3},{8},{9},{10},{11},{12}",t,dt,system,100.0*(1.0-(double)m.avail/m.total),m.avail/1048576.0,m.total/1048576.0,change,Idle(),app,power.ac,power.percent,power.saver,discharge));
        prevIdle=idle;prevTotal=k+u;lastTime=t;
        if(target%60==0 || target>=seconds){
          f.Flush();
          if(p!=null)Verify(p.Id);
          else if(Process.GetProcessesByName("pulso").Length!=0)throw new Exception("PULSO detectado durante la base.");
          Console.WriteLine("{0:HH:mm:ss} {1} {2:F1} s | intervalos con actividad: {3}",DateTime.Now,p==null?"Base":live?"Real":"Simulacion",t,events);
        }
      }
    }
  }
}
'@
}
function Write-BenchStatus([string]$message){
    $line=(Get-Date -Format o)+" "+$message
    Add-Content -LiteralPath (Join-Path $dir 'sesion.txt') -Value $line
    Write-Output $line
}
Write-Output $dir
Write-BenchStatus "SHA256=$((Get-FileHash $binary).Hash) CPU_logicas=$([Environment]::ProcessorCount) Windows=$([Environment]::OSVersion.Version)"
$p=$null
try{
    if(![Reposo]::StayAwake($true)){throw 'Fallo la solicitud temporal de mantener el equipo despierto.'}
    Write-BenchStatus "Inactividad inicial $([Reposo]::Idle()) s. Esperando al menos 30 s sin entrada."
    while([Reposo]::Idle() -lt 30){Start-Sleep -Seconds 5}
    if(Get-Process -Name pulso -ErrorAction SilentlyContinue){throw 'PULSO activo antes de comenzar.'}
    Write-BenchStatus "Comienza base"
    [Reposo]::Run((Join-Path $dir "Base.csv"),$Segundos,$null)
    Write-BenchStatus "Termina base"
    if($SoloBase){return}
    if(Get-Process -Name pulso -ErrorAction SilentlyContinue){throw 'Otra instancia en ejecucion.'}
    $info=[Diagnostics.ProcessStartInfo]::new()
    $info.FileName=$binary
    $info.Arguments="--tray"
    $info.WindowStyle="Hidden"
    $info.UseShellExecute=$false
    $info.EnvironmentVariables['LOCALAPPDATA']=$profileDir
    $p=[Diagnostics.Process]::Start($info)
    Write-BenchStatus "PULSO PID=$($p.Id), perfil vacio. Estabilizacion de 30 s."
    Start-Sleep -Seconds 30
    [Reposo]::Verify($p.Id)
    if($Perfiles){
        $settings=Join-Path $profileDir "PULSO-Alpha"
        $names=@("Equilibrado","Ahorro","Rendimiento","Personalizado")
        foreach($index in 0,1,2,3){
            $name=$names[$index]
            if($SoloPerfil -and ($SoloPerfil -notcontains $name)){continue}
            [Reposo]::Select($p.Id,$index)
            if((Get-Content -LiteralPath (Join-Path $settings "perfil.txt") -Raw) -cne $name){throw 'Perfil incorrecto'}
            $modes=if($index%2 -eq 0){'Simulacion','Real'}else{'Real','Simulacion'}
            foreach($mode in $modes) {
                if(Test-Path -LiteralPath (Join-Path $settings "permitidas.txt")){throw 'Permisos inesperados'}
                if($mode -eq 'Real'){[Reposo]::Real($p.Id,$name)}
                Start-Sleep -Seconds 5
                Write-BenchStatus "$name $mode"
                [Reposo]::Run((Join-Path $dir "$name-$mode.csv"),$Segundos,$p)
                [Reposo]::Simulate($p.Id)
            }
        }
        Write-BenchStatus "Termina matriz de perfiles"
        return
    }
    Write-BenchStatus "Comienza simulacion verificada"
    $duration=if($Prolongado){3600}else{$Segundos}
    [Reposo]::Run((Join-Path $dir "Simulacion.csv"),$duration,$p)
    [Reposo]::Verify($p.Id)
    Write-BenchStatus "Termina simulacion verificada"
}finally{
    $null=[Reposo]::StayAwake($false)
    if($null -ne $p -and !$p.HasExited){
        [Reposo]::Exit($p.Id)
        if(!$p.WaitForExit(10000)){throw "No respondio la salida de la instancia de prueba."}
        Write-BenchStatus "PULSO cerrado. Codigo $($p.ExitCode)"
    }
}
