//! Windows: liga um programa sem os poderes de administrador (token restrito).
//!
//! O `postgres.exe` se recusa a rodar quando o processo é de administrador ("Execução do servidor
//! PostgreSQL por um usuário com permissões administrativas não é permitida"). Isso acontece quando
//! o Eng roda elevado: UAC desligado, conta "Administrador", "Executar como administrador".
//! É o mesmo que o `pg_ctl` faz por dentro: tira os grupos Administradores e Usuários Avançados
//! (ficam só para negar) e todos os privilégios, e liga o programa com esse token. Fazemos aqui em
//! vez de usar o `pg_ctl start` para continuar com o processo em mãos (o vigia do banco vê a saída
//! e o código de erro, como antes).

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    CloseHandle, SetHandleInformation, GENERIC_ALL, HANDLE, HANDLE_FLAG_INHERIT, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::{
    AclSizeInformation, AddAccessAllowedAceEx, AddAce, AllocateAndInitializeSid,
    CreateRestrictedToken, FreeSid, GetAce, GetAclInformation, GetLengthSid, GetTokenInformation,
    InitializeAcl, SetTokenInformation, TokenDefaultDacl, TokenUser, ACCESS_ALLOWED_ACE,
    ACE_HEADER, ACL, ACL_REVISION, ACL_SIZE_INFORMATION, DISABLE_MAX_PRIVILEGE, OBJECT_INHERIT_ACE,
    PSID, SECURITY_NT_AUTHORITY, SID_AND_ATTRIBUTES, TOKEN_ALL_ACCESS, TOKEN_DEFAULT_DACL,
    TOKEN_INFORMATION_CLASS, TOKEN_USER,
};
use windows_sys::Win32::System::Threading::{
    CreateProcessAsUserW, GetCurrentProcess, GetExitCodeProcess, OpenProcessToken,
    TerminateProcess, WaitForSingleObject, CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT,
    PROCESS_INFORMATION, STARTF_USESTDHANDLES, STARTUPINFOW,
};

const SECURITY_BUILTIN_DOMAIN_RID: u32 = 32;
const DOMAIN_ALIAS_RID_ADMINS: u32 = 544;
const DOMAIN_ALIAS_RID_POWER_USERS: u32 = 547;

/// Processo ligado com token restrito. Fecha o handle ao sair (não mata o processo).
pub struct Restrito {
    processo: HANDLE,
    /// Identificador do processo no Windows.
    pub pid: u32,
}

// o HANDLE de processo pode ser usado de qualquer thread
unsafe impl Send for Restrito {}
unsafe impl Sync for Restrito {}

impl Restrito {
    /// Liga `exe args`, entrada e saída padrão em NUL e erros acrescentados em `log`.
    pub fn iniciar(exe: &Path, args: &[OsString], log: &Path) -> io::Result<Self> {
        let erros = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)?;
        let nul_entrada = File::open("NUL")?;
        let nul_saida = std::fs::OpenOptions::new().write(true).open("NUL")?;
        for f in [&erros, &nul_entrada, &nul_saida] {
            herdavel(f)?;
        }

        let token = token_restrito()?;
        let mut linha: Vec<u16> = linha_de_comando(exe.as_os_str(), args)
            .encode_wide()
            .chain(Some(0))
            .collect();
        let exe_w: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();

        let mut si: STARTUPINFOW = unsafe { std::mem::zeroed() };
        si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        si.dwFlags = STARTF_USESTDHANDLES;
        si.hStdInput = nul_entrada.as_raw_handle() as HANDLE;
        si.hStdOutput = nul_saida.as_raw_handle() as HANDLE;
        si.hStdError = erros.as_raw_handle() as HANDLE;
        let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            CreateProcessAsUserW(
                token,
                exe_w.as_ptr(),
                linha.as_mut_ptr(),
                null(),
                null(),
                1, // herda só os três acima (os demais handles do Rust não são herdáveis)
                CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
                null(),
                null(),
                &si,
                &mut pi,
            )
        };
        let erro = io::Error::last_os_error();
        unsafe { CloseHandle(token) };
        if ok == 0 {
            return Err(erro);
        }
        unsafe { CloseHandle(pi.hThread) };
        Ok(Restrito {
            processo: pi.hProcess,
            pid: pi.dwProcessId,
        })
    }

    /// `Some(código)` se já saiu.
    pub fn try_wait(&mut self) -> io::Result<Option<u32>> {
        if unsafe { WaitForSingleObject(self.processo, 0) } != WAIT_OBJECT_0 {
            return Ok(None);
        }
        let mut codigo = 0u32;
        if unsafe { GetExitCodeProcess(self.processo, &mut codigo) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Some(codigo))
    }

    /// Encerra o processo.
    pub fn kill(&mut self) -> io::Result<()> {
        if unsafe { TerminateProcess(self.processo, 1) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for Restrito {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.processo) };
    }
}

fn herdavel(f: &File) -> io::Result<()> {
    let h = f.as_raw_handle() as HANDLE;
    if unsafe { SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Token do próprio processo sem Administradores/Usuários Avançados e sem privilégios.
fn token_restrito() -> io::Result<HANDLE> {
    unsafe {
        let mut atual: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut atual) == 0 {
            return Err(io::Error::last_os_error());
        }
        let admins = match sid_local(DOMAIN_ALIAS_RID_ADMINS) {
            Ok(sid) => sid,
            Err(e) => {
                CloseHandle(atual);
                return Err(e);
            }
        };
        let avancados = match sid_local(DOMAIN_ALIAS_RID_POWER_USERS) {
            Ok(sid) => sid,
            Err(e) => {
                FreeSid(admins);
                CloseHandle(atual);
                return Err(e);
            }
        };
        let desligar = [
            SID_AND_ATTRIBUTES {
                Sid: admins,
                Attributes: 0,
            },
            SID_AND_ATTRIBUTES {
                Sid: avancados,
                Attributes: 0,
            },
        ];
        let mut restrito: HANDLE = null_mut();
        let ok = CreateRestrictedToken(
            atual,
            DISABLE_MAX_PRIVILEGE,
            desligar.len() as u32,
            desligar.as_ptr(),
            0,
            null(),
            0,
            null(),
            &mut restrito,
        );
        let e = io::Error::last_os_error();
        FreeSid(admins);
        FreeSid(avancados);
        CloseHandle(atual);
        if ok == 0 {
            return Err(e);
        }
        if let Err(e) = usuario_no_dacl_padrao(restrito) {
            CloseHandle(restrito);
            return Err(e);
        }
        Ok(restrito)
    }
}

/// O SID de um grupo embutido da máquina (Administradores, Usuários avançados).
unsafe fn sid_local(rid: u32) -> io::Result<PSID> {
    let mut sid: PSID = null_mut();
    let ok = AllocateAndInitializeSid(
        &SECURITY_NT_AUTHORITY,
        2,
        SECURITY_BUILTIN_DOMAIN_RID,
        rid,
        0,
        0,
        0,
        0,
        0,
        0,
        &mut sid,
    );
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(sid)
}

/// Lê uma informação de tamanho variável do token.
unsafe fn info_do_token(token: HANDLE, classe: TOKEN_INFORMATION_CLASS) -> io::Result<Vec<u64>> {
    let mut tamanho = 0u32;
    GetTokenInformation(token, classe, null_mut(), 0, &mut tamanho);
    if tamanho == 0 {
        return Err(io::Error::last_os_error());
    }
    // u64: alinhamento suficiente para as estruturas do Windows
    let mut buf = vec![0u64; (tamanho as usize).div_ceil(8)];
    if GetTokenInformation(
        token,
        classe,
        buf.as_mut_ptr().cast(),
        tamanho,
        &mut tamanho,
    ) == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(buf)
}

/// Põe o próprio usuário na DACL padrão do token restrito (o `AddUserToTokenDacl` do
/// PostgreSQL). Num administrador elevado, a DACL padrão libera "Administradores" — que no
/// token restrito só serve para negar —, e o processo novo não consegue abrir os próprios
/// objetos: o Windows o encerra com 0xC0000142 (falha ao iniciar DLL) antes de rodar.
unsafe fn usuario_no_dacl_padrao(token: HANDLE) -> io::Result<()> {
    let dacl_buf = info_do_token(token, TokenDefaultDacl)?;
    let dacl = (*(dacl_buf.as_ptr() as *const TOKEN_DEFAULT_DACL)).DefaultDacl;
    let usuario_buf = info_do_token(token, TokenUser)?;
    let sid = (*(usuario_buf.as_ptr() as *const TOKEN_USER)).User.Sid;

    let mut info = ACL_SIZE_INFORMATION::default();
    if !dacl.is_null()
        && GetAclInformation(
            dacl,
            (&mut info as *mut ACL_SIZE_INFORMATION).cast(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        ) == 0
    {
        return Err(io::Error::last_os_error());
    }
    let tamanho = std::mem::size_of::<ACL>() as u32
        + info.AclBytesInUse
        + std::mem::size_of::<ACCESS_ALLOWED_ACE>() as u32
        + GetLengthSid(sid)
        - std::mem::size_of::<u32>() as u32;
    let mut nova = vec![0u64; (tamanho as usize).div_ceil(8)];
    let nova_acl = nova.as_mut_ptr() as *mut ACL;
    if InitializeAcl(nova_acl, tamanho, ACL_REVISION) == 0 {
        return Err(io::Error::last_os_error());
    }
    // copia as entradas que já existiam
    for i in 0..info.AceCount {
        let mut ace: *mut core::ffi::c_void = null_mut();
        if GetAce(dacl, i, &mut ace) == 0 {
            return Err(io::Error::last_os_error());
        }
        let tam = (*(ace as *const ACE_HEADER)).AceSize as u32;
        if AddAce(nova_acl, ACL_REVISION, u32::MAX, ace, tam) == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    if AddAccessAllowedAceEx(nova_acl, ACL_REVISION, OBJECT_INHERIT_ACE, GENERIC_ALL, sid) == 0 {
        return Err(io::Error::last_os_error());
    }
    let nova_padrao = TOKEN_DEFAULT_DACL {
        DefaultDacl: nova_acl,
    };
    if SetTokenInformation(
        token,
        TokenDefaultDacl,
        (&nova_padrao as *const TOKEN_DEFAULT_DACL).cast(),
        std::mem::size_of::<TOKEN_DEFAULT_DACL>() as u32 + tamanho,
    ) == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Monta a linha de comando com as aspas do Windows (regras do CommandLineToArgvW).
fn linha_de_comando(exe: &OsStr, args: &[OsString]) -> OsString {
    let mut s = OsString::new();
    citar(&mut s, exe);
    for a in args {
        s.push(" ");
        citar(&mut s, a);
    }
    s
}

fn citar(saida: &mut OsString, arg: &OsStr) {
    let texto = arg.to_string_lossy();
    if !texto.is_empty() && !texto.contains([' ', '\t', '"']) {
        saida.push(arg);
        return;
    }
    let mut r = String::from("\"");
    let mut barras = 0usize;
    for c in texto.chars() {
        match c {
            '\\' => barras += 1,
            '"' => {
                r.push_str(&"\\".repeat(barras * 2 + 1));
                r.push('"');
                barras = 0;
            }
            _ => {
                r.push_str(&"\\".repeat(barras));
                barras = 0;
                r.push(c);
            }
        }
    }
    r.push_str(&"\\".repeat(barras * 2));
    r.push('"');
    saida.push(r);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aspas_seguem_as_regras_do_windows() {
        let l = linha_de_comando(
            OsStr::new(r"C:\Program Files\pg\postgres.exe"),
            &[
                "-D".into(),
                r"C:\Users\Denys Pinto\dados\".into(),
                "-c".into(),
                "log_line_prefix=%m [%p] ".into(),
                r#"a"b"#.into(),
            ],
        );
        assert_eq!(
            l.to_string_lossy(),
            r#""C:\Program Files\pg\postgres.exe" -D "C:\Users\Denys Pinto\dados\\" -c "log_line_prefix=%m [%p] " "a\"b""#
        );
    }
}
