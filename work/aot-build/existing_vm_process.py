"""Read-only Windows process handle for a verified, already-running task VM."""
import ctypes,subprocess
from ctypes import wintypes

class ExistingVmProcess:
    def __init__(self,pid):
        self.pid=int(pid);self.returncode=None
        self.api=ctypes.WinDLL('kernel32',use_last_error=True)
        self.api.OpenProcess.argtypes=[wintypes.DWORD,wintypes.BOOL,wintypes.DWORD];self.api.OpenProcess.restype=wintypes.HANDLE
        self.api.GetExitCodeProcess.argtypes=[wintypes.HANDLE,ctypes.POINTER(wintypes.DWORD)];self.api.GetExitCodeProcess.restype=wintypes.BOOL
        self.api.WaitForSingleObject.argtypes=[wintypes.HANDLE,wintypes.DWORD];self.api.WaitForSingleObject.restype=wintypes.DWORD
        self.api.CloseHandle.argtypes=[wintypes.HANDLE];self.api.CloseHandle.restype=wintypes.BOOL
        self.handle=self.api.OpenProcess(0x100000|0x1000,False,self.pid)
        if not self.handle:raise ctypes.WinError(ctypes.get_last_error())
    def poll(self):
        if self.returncode is not None:return self.returncode
        result=self.api.WaitForSingleObject(self.handle,0)
        if result==258:return None
        if result!=0:raise ctypes.WinError(ctypes.get_last_error())
        code=wintypes.DWORD()
        if not self.api.GetExitCodeProcess(self.handle,ctypes.byref(code)):raise ctypes.WinError(ctypes.get_last_error())
        self.returncode=code.value
        return self.returncode
    def wait(self,timeout=None):
        result=self.api.WaitForSingleObject(self.handle,0xffffffff if timeout is None else max(0,int(timeout*1000)))
        if result==258:raise subprocess.TimeoutExpired(['existing-task-vm',str(self.pid)],timeout)
        if result!=0:raise ctypes.WinError(ctypes.get_last_error())
        return self.poll()
    def close(self):
        if getattr(self,'handle',None):self.api.CloseHandle(self.handle);self.handle=None
    def __del__(self):self.close()
