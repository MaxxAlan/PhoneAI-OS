import React, { useState } from 'react';
import { Card, Button, Input, MessageBox } from './ui';
import { useAuthContext } from '../contexts/AuthContext';

// --- Certificate Item Component ---
const CertificateItem: React.FC<{ url: string; index: number }> = ({ url, index }) => {
  const [loadError, setLoadError] = useState(false);
  const isMockUrl = url.startsWith('https://example.com');

  return (
    <div className="bg-white rounded-xl shadow-lg overflow-hidden transition-transform duration-300 hover:-translate-y-1 hover:shadow-xl border border-gray-200/80">
      <div className="p-4 border-b border-gray-200">
        <h4 className="text-md font-semibold text-gray-800 truncate">📄 Chứng chỉ {index + 1}</h4>
      </div>
      <div className="p-4 space-y-3">
        <a href={url} target="_blank" rel="noopener noreferrer" className="text-indigo-600 hover:underline break-all font-mono text-xs">
          {url}
        </a>
        <div className="bg-gray-100 rounded-lg aspect-video flex items-center justify-center">
          {loadError || isMockUrl ? (
            <div className="text-center text-gray-500 p-4">
               <svg xmlns="http://www.w3.org/2000/svg" className="mx-auto h-12 w-12 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
              </svg>
              <p className="mt-2 text-sm font-semibold">{isMockUrl ? 'Ảnh xem trước ảo' : 'Không thể tải preview'}</p>
              <p className="text-xs mt-1">Click vào link bên trên để xem chi tiết.</p>
            </div>
          ) : (
            <iframe
              src={url}
              title={`Certificate ${index + 1}`}
              className="w-full h-full border-none"
              onError={() => setLoadError(true)}
              loading="lazy"
            ></iframe>
          )}
        </div>
      </div>
    </div>
  );
};

// --- Certificates View ---
const CertificatesView: React.FC = () => {
    const { user } = useAuthContext();
    const certificates = user?.certificates || [];

    return (
        <div>
            <h3 className="text-2xl font-bold text-gray-800 mb-6">Chứng Chỉ Của Bạn</h3>
            {certificates.length > 0 ? (
            <div className="grid grid-cols-1 lg:grid-cols-2 2xl:grid-cols-3 gap-6">
                {certificates.map((cert, index) => (
                <CertificateItem key={index} url={cert} index={index} />
                ))}
            </div>
            ) : (
            <MessageBox message="Không tìm thấy chứng chỉ nào được liên kết với tài khoản này." type="info" />
            )}
        </div>
    );
};

// --- Profile Settings View ---
const ProfileSettingsView: React.FC = () => {
  const { user, updateProfile, changePassword } = useAuthContext();
  const currentUser = user!; 

  const [name, setName] = useState(currentUser.name);
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [confirmNewPassword, setConfirmNewPassword] = useState('');
  
  const [nameError, setNameError] = useState<string|null>(null);
  const [passError, setPassError] = useState<string|null>(null);
  const [nameSuccess, setNameSuccess] = useState<string|null>(null);
  const [passSuccess, setPassSuccess] = useState<string|null>(null);
  
  const [isNameLoading, setIsNameLoading] = useState(false);
  const [isPassLoading, setIsPassLoading] = useState(false);
  
  const handleNameUpdate = async (e: React.FormEvent) => {
    e.preventDefault();
    setNameError(null);
    setNameSuccess(null);
    if (!name.trim()) {
        setNameError("Tên không được để trống.");
        return;
    }
    setIsNameLoading(true);
    try {
        await updateProfile(currentUser.email, name);
        setNameSuccess("Cập nhật tên thành công!");
    } catch(err) {
        setNameError(err instanceof Error ? err.message : "Lỗi cập nhật tên.");
    } finally {
        setIsNameLoading(false);
    }
  }

  const handlePasswordChange = async (e: React.FormEvent) => {
    e.preventDefault();
    setPassError(null);
    setPassSuccess(null);
    if (!currentPassword || !newPassword || !confirmNewPassword) {
        setPassError("Vui lòng điền đầy đủ các trường mật khẩu.");
        return;
    }
    if (newPassword !== confirmNewPassword) {
        setPassError("Mật khẩu mới không khớp.");
        return;
    }
    setIsPassLoading(true);
    try {
        await changePassword(currentUser.email, currentPassword, newPassword);
        setPassSuccess("Đổi mật khẩu thành công!");
        setCurrentPassword('');
        setNewPassword('');
        setConfirmNewPassword('');
    } catch(err) {
        setPassError(err instanceof Error ? err.message : "Lỗi đổi mật khẩu.");
    } finally {
        setIsPassLoading(false);
    }
  }

  return (
    <div className="text-left">
      <h3 className="text-2xl font-bold text-gray-800 mb-6">Cài Đặt Tài Khoản</h3>
      <div className="space-y-10 max-w-2xl">
        <Card className="!p-6 text-left !shadow-md">
            <form onSubmit={handleNameUpdate} className="space-y-4">
                <h4 className="text-xl font-semibold text-gray-700">Thông tin cá nhân</h4>
                {nameError && <MessageBox type="error" message={nameError} />}
                {nameSuccess && <MessageBox type="success" message={nameSuccess} />}
                <Input label="Email" id="profile-email" type="email" value={currentUser.email} disabled className="bg-gray-100" />
                <Input label="Tên hiển thị" id="profile-name" type="text" value={name} onChange={e => setName(e.target.value)} />
                <div className="pt-2">
                    <Button type="submit" isLoading={isNameLoading} className="sm:w-auto">Lưu thay đổi</Button>
                </div>
            </form>
        </Card>
        
        <Card className="!p-6 text-left !shadow-md">
            <form onSubmit={handlePasswordChange} className="space-y-4">
                <h4 className="text-xl font-semibold text-gray-700">Đổi mật khẩu</h4>
                {passError && <MessageBox type="error" message={passError} />}
                {passSuccess && <MessageBox type="success" message={passSuccess} />}
                <Input label="Mật khẩu hiện tại" id="current-password" type="password" value={currentPassword} onChange={e => setCurrentPassword(e.target.value)} />
                <Input label="Mật khẩu mới" id="new-password" type="password" value={newPassword} onChange={e => setNewPassword(e.target.value)} />
                <Input label="Xác nhận mật khẩu mới" id="confirm-new-password" type="password" value={confirmNewPassword} onChange={e => setConfirmNewPassword(e.target.value)} />
                <div className="pt-2">
                    <Button type="submit" isLoading={isPassLoading} className="sm:w-auto">Đổi Mật Khẩu</Button>
                </div>
            </form>
        </Card>
      </div>
    </div>
  );
}

// --- Sidebar Navigation Button ---
const NavButton: React.FC<{
    onClick: () => void;
    isActive: boolean;
    children: React.ReactNode;
}> = ({ onClick, isActive, children }) => (
    <button
        onClick={onClick}
        className={`w-full flex items-center space-x-3 px-4 py-3 rounded-lg text-left transition-colors duration-200 ${
            isActive
                ? 'bg-indigo-100 text-indigo-700 font-semibold'
                : 'text-gray-600 hover:bg-gray-200/60'
        }`}
    >
        {children}
    </button>
);


// --- Main Dashboard Component ---
type View = 'certificates' | 'settings';

export const Dashboard: React.FC = () => {
  const { user, logout } = useAuthContext();
  const [activeView, setActiveView] = useState<View>('certificates');
  
  if (!user) return null;

  return (
    <div className="w-full max-w-screen-2xl h-[95vh] flex font-sans">
      <div className="bg-white/80 backdrop-blur-2xl rounded-2xl shadow-2xl flex w-full overflow-hidden border border-gray-200/80">
        {/* Sidebar */}
        <aside className="w-64 flex-shrink-0 bg-gray-50/70 p-4 flex flex-col border-r border-gray-200/80">
          <div className="flex items-center space-x-2 px-2 pb-4 border-b border-gray-200/80">
            <div className="w-10 h-10 bg-gradient-to-tr from-indigo-500 to-purple-500 rounded-full flex items-center justify-center text-white font-bold text-xl">
                {user.name.charAt(0)}
            </div>
            <div>
              <p className="font-bold text-gray-800 text-sm truncate">{user.name}</p>
              <p className="text-gray-500 text-xs truncate">{user.email}</p>
            </div>
          </div>
          
          <nav className="mt-6 space-y-2">
            <NavButton onClick={() => setActiveView('certificates')} isActive={activeView === 'certificates'}>
                <svg xmlns="http://www.w3.org/2000/svg" className="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" /></svg>
                <span>Chứng Chỉ</span>
            </NavButton>
            <NavButton onClick={() => setActiveView('settings')} isActive={activeView === 'settings'}>
                <svg xmlns="http://www.w3.org/2000/svg" className="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" /><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" /></svg>
                <span>Cài Đặt</span>
            </NavButton>
          </nav>

          <div className="mt-auto">
             <Button onClick={logout} variant="secondary" className="w-full !bg-gray-200 !text-gray-700 hover:!bg-gray-300">
                Đăng Xuất
            </Button>
          </div>
        </aside>

        {/* Main Content */}
        <main className="flex-1 p-6 sm:p-8 lg:p-10 bg-white overflow-y-auto">
            {activeView === 'certificates' && <CertificatesView />}
            {activeView === 'settings' && <ProfileSettingsView />}
        </main>
      </div>
    </div>
  );
};