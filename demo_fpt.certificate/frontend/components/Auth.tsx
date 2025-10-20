import React, { useState } from 'react';
import { useAuthContext } from '../contexts/AuthContext';
import { Card, MessageBox, Input, Button } from './ui';

type AuthView = 'login' | 'register' | 'otp' | 'forgot_password' | 'forgot_password_otp';

interface ScreenProps {
  setView: (view: AuthView) => void;
  setEmailForOtp: (email: string) => void;
}

// --- Login Screen ---
const LoginScreen: React.FC<ScreenProps> = ({ setView }) => {
  const { login } = useAuthContext();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    if (!email || !password) {
      setError("Vui lòng nhập đầy đủ email và mật khẩu.");
      return;
    }
    setIsLoading(true);
    try {
      await login(email, password);
      // No need to call onLoginSuccess, the context change will trigger re-render
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Đã có lỗi xảy ra.');
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <Card>
      <h2 className="text-3xl font-bold text-gray-800 mb-2">🎓 Chào Mừng Trở Lại</h2>
      <p className="text-gray-500 mb-6">Đăng nhập để xem chứng chỉ của bạn.</p>
      {error && <MessageBox message={error} type="error" />}
      <form onSubmit={handleSubmit} className="space-y-4">
        <Input label="Email" id="email" type="email" value={email} onChange={e => setEmail(e.target.value)} autoComplete="username" />
        <Input label="Mật khẩu" id="password" type="password" value={password} onChange={e => setPassword(e.target.value)} autoComplete="current-password" />
        <Button type="submit" isLoading={isLoading}>Đăng Nhập</Button>
      </form>
      <div className="mt-6 text-sm">
        <button onClick={() => setView('forgot_password')} className="text-indigo-600 hover:underline">Quên mật khẩu?</button>
        <p className="text-gray-600 mt-2">
          Chưa có tài khoản?{' '}
          <button onClick={() => setView('register')} className="font-semibold text-indigo-600 hover:underline">Đăng ký ngay</button>
        </p>
      </div>
    </Card>
  );
};


// --- Register Screen ---
const RegisterScreen: React.FC<ScreenProps> = ({ setView, setEmailForOtp }) => {
  const { register } = useAuthContext();
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [success, setSuccess] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSuccess(null);
    if (!name || !email || !password || !confirmPassword) {
      setError("Vui lòng điền đầy đủ thông tin.");
      return;
    }
    if (password !== confirmPassword) {
      setError("Mật khẩu không khớp.");
      return;
    }
    setIsLoading(true);
    try {
      const { otp } = await register(name, email, password);
      setSuccess(`Một mã OTP đã được gửi (Mã giả lập: ${otp}). Vui lòng kiểm tra và nhập vào màn hình tiếp theo.`);
      setEmailForOtp(email);
      setTimeout(() => setView('otp'), 2000);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Đã có lỗi xảy ra.');
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <Card>
      <h2 className="text-3xl font-bold text-gray-800 mb-2">Tạo Tài Khoản Mới</h2>
      <p className="text-gray-500 mb-6">Bắt đầu hành trình của bạn với chúng tôi.</p>
      {error && <MessageBox message={error} type="error" />}
      {success && <MessageBox message={success} type="info" />}
      <form onSubmit={handleSubmit} className="space-y-4">
        <Input label="Tên hiển thị" id="name" type="text" value={name} onChange={e => setName(e.target.value)} />
        <Input label="Email" id="email" type="email" value={email} onChange={e => setEmail(e.target.value)} autoComplete="email" />
        <Input label="Mật khẩu" id="password" type="password" value={password} onChange={e => setPassword(e.target.value)} autoComplete="new-password" />
        <Input label="Xác nhận mật khẩu" id="confirmPassword" type="password" value={confirmPassword} onChange={e => setConfirmPassword(e.target.value)} autoComplete="new-password" />
        <Button type="submit" isLoading={isLoading}>Đăng Ký</Button>
      </form>
      <div className="mt-6 text-sm">
        <p className="text-gray-600">
          Đã có tài khoản?{' '}
          <button onClick={() => setView('login')} className="font-semibold text-indigo-600 hover:underline">Đăng nhập</button>
        </p>
      </div>
    </Card>
  );
};


// --- OTP Screen ---
const OtpScreen: React.FC<ScreenProps & { email: string }> = ({ setView, email }) => {
    const { verifyOtpAndCreateUser } = useAuthContext();
    const [otp, setOtp] = useState('');
    const [error, setError] = useState<string | null>(null);
    const [isLoading, setIsLoading] = useState(false);

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setError(null);
        setIsLoading(true);
        try {
            await verifyOtpAndCreateUser(otp);
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Đã có lỗi xảy ra.');
        } finally {
            setIsLoading(false);
        }
    }

    return (
        <Card>
            <h2 className="text-3xl font-bold text-gray-800 mb-2">Xác Minh Tài Khoản</h2>
            <p className="text-gray-500 mb-6">Một mã OTP đã được gửi đến Discord liên kết với <span className="font-bold">{email}</span>. Vui lòng nhập mã vào đây.</p>
            {error && <MessageBox message={error} type="error" />}
            <form onSubmit={handleSubmit} className="space-y-4">
                <Input label="Mã OTP" id="otp" type="text" value={otp} onChange={e => setOtp(e.target.value)} />
                <Button type="submit" isLoading={isLoading}>Xác Minh</Button>
            </form>
             <div className="mt-6 text-sm">
                <button onClick={() => setView('register')} className="text-indigo-600 hover:underline">Quay lại đăng ký</button>
            </div>
        </Card>
    );
};

// --- Forgot Password Screen ---
const ForgotPasswordScreen: React.FC<ScreenProps> = ({ setView, setEmailForOtp }) => {
    const { sendPasswordResetOtp } = useAuthContext();
    const [email, setEmail] = useState('');
    const [error, setError] = useState<string | null>(null);
    const [success, setSuccess] = useState<string | null>(null);
    const [isLoading, setIsLoading] = useState(false);
    
    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setError(null);
        setSuccess(null);
        setIsLoading(true);
        try {
            const { otp } = await sendPasswordResetOtp(email);
            setSuccess(`Một mã OTP đã được gửi (Mã giả lập: ${otp}). Vui lòng kiểm tra và nhập vào màn hình tiếp theo để đặt lại mật khẩu.`);
            setEmailForOtp(email);
        } catch(err) {
            setError(err instanceof Error ? err.message : 'Đã có lỗi xảy ra.');
        } finally {
            setIsLoading(false);
        }
    };

    return (
        <Card>
            <h2 className="text-2xl font-bold text-gray-800 mb-4">Quên Mật Khẩu</h2>
            <p className="text-gray-500 mb-6">Nhập email của bạn để nhận mã OTP đặt lại mật khẩu.</p>
            {error && <MessageBox message={error} type="error" />}
            {success && <MessageBox message={success} type="info" />}
            <form onSubmit={handleSubmit} className="space-y-4">
                <Input label="Email" id="email-forgot" type="email" value={email} onChange={e => setEmail(e.target.value)} />
                <Button type="submit" isLoading={isLoading}>Gửi mã OTP</Button>
            </form>
            <div className="mt-6 text-sm">
                <button onClick={() => setView('login')} className="text-indigo-600 hover:underline">Quay lại Đăng nhập</button>
            </div>
        </Card>
    )
}


// --- Main Auth Component ---
export const Auth: React.FC = () => {
  const [view, setView] = useState<AuthView>('login');
  const [emailForOtp, setEmailForOtp] = useState('');

  const renderView = () => {
    switch (view) {
      case 'register':
        return <RegisterScreen setView={setView} setEmailForOtp={setEmailForOtp} />;
      case 'otp':
        return <OtpScreen setView={setView} email={emailForOtp} setEmailForOtp={setEmailForOtp}/>;
      case 'forgot_password':
        return <ForgotPasswordScreen setView={setView} setEmailForOtp={setEmailForOtp} />;
      case 'login':
      default:
        return <LoginScreen setView={setView} setEmailForOtp={setEmailForOtp} />;
    }
  };

  return (
    <div className="w-full max-w-md">
      {renderView()}
    </div>
  );
};
