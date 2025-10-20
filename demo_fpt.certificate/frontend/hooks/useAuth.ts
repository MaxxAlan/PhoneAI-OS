import { useState, useCallback } from 'react';
import type { User } from '../types';

// --- MOCK DATABASE ---
// Defined at the module level to act as a persistent in-memory store
// for the duration of the app session. This makes it clear it's client-side.

const adminCertificates = Array.from({ length: 10 }, (_, i) => `https://example.com/cert/admin-cert-${i + 1}`);

const db = {
    users: [
      {
        name: "Admin User",
        email: "admin@test.com",
        certificates: adminCertificates,
      },
      {
        name: "Alan Doe",
        email: "test@example.com",
        certificates: [
          "https://www.coursera.org/account/accomplishments/verify/EXAMPLE1",
          "https://www.coursera.org/account/accomplishments/verify/EXAMPLE2"
        ],
      }
    ] as User[],
    passwords: new Map<string, string>([
        ["admin@test.com", "0000"],
        ["test@example.com", "coursera"]
    ]),
};

// Simulates a network request delay for better UX
const delay = (ms: number) => new Promise(res => setTimeout(res, ms));

export const useAuth = () => {
    const [user, setUser] = useState<User | null>(null);

    const login = useCallback(async (email: string, pass: string): Promise<void> => {
        await delay(1000);
        const foundUser = db.users.find(u => u.email.toLowerCase() === email.toLowerCase());
        if (foundUser && db.passwords.get(foundUser.email) === pass) {
            setUser(foundUser);
        } else {
            throw new Error("Email hoặc mật khẩu không đúng.");
        }
    }, []);

    const logout = useCallback(() => {
        setUser(null);
    }, []);

    const register = useCallback(async (name: string, email: string, pass: string): Promise<{ otp: string }> => {
        await delay(1500);
        if (db.users.some(u => u.email.toLowerCase() === email.toLowerCase())) {
          throw new Error("Email này đã được sử dụng.");
        }
        console.log(`-- MOCK DISCORD BOT --
        Gửi OTP đến người dùng liên kết với email: ${email}`);
        const otp = Math.floor(100000 + Math.random() * 900000).toString();
        console.log(`OTP của bạn là: ${otp}`);
        
        sessionStorage.setItem('unverified_user', JSON.stringify({ name, email, pass }));
        return { otp };
    }, []);
    
    const verifyOtpAndCreateUser = useCallback(async (otp: string): Promise<void> => {
        await delay(1000);
        const unverifiedUserStr = sessionStorage.getItem('unverified_user');
        if (!unverifiedUserStr) {
          throw new Error("Không tìm thấy phiên đăng ký. Vui lòng thử lại.");
        }
        if (otp.length !== 6 || !/^\d{6}$/.test(otp)) {
          throw new Error("Mã OTP không hợp lệ.");
        }
        
        const { name, email, pass } = JSON.parse(unverifiedUserStr);
        const newUser: User = { name, email, certificates: [] };
        db.users.push(newUser);
        db.passwords.set(email, pass);
        
        sessionStorage.removeItem('unverified_user');
        setUser(newUser);
    }, []);
    
    const sendPasswordResetOtp = useCallback(async (email: string): Promise<{ otp: string }> => {
        await delay(1000);
        if (!db.users.some(u => u.email.toLowerCase() === email.toLowerCase())) {
         throw new Error("Không tìm thấy tài khoản nào với email này.");
       }
       console.log(`-- MOCK DISCORD BOT --
       Gửi OTP đặt lại mật khẩu đến người dùng: ${email}`);
       const otp = Math.floor(100000 + Math.random() * 900000).toString();
       console.log(`OTP của bạn là: ${otp}`);
       return { otp };
     }, []);

    const updateProfile = useCallback(async (email: string, newName: string): Promise<void> => {
        await delay(800);
        const userToUpdate = db.users.find(u => u.email.toLowerCase() === email.toLowerCase());
        if (!userToUpdate) {
          throw new Error("Không tìm thấy người dùng.");
        }
        userToUpdate.name = newName;
        setUser({ ...userToUpdate });
    }, []);

    const changePassword = useCallback(async (email: string, oldPass: string, newPass: string): Promise<void> => {
        await delay(1000);
        const userToUpdate = db.users.find(u => u.email.toLowerCase() === email.toLowerCase());
        if (!userToUpdate || db.passwords.get(userToUpdate.email) !== oldPass) {
          throw new Error("Mật khẩu hiện tại không chính xác.");
        }
        db.passwords.set(email, newPass);
    }, []);

    return {
        user,
        login,
        logout,
        register,
        verifyOtpAndCreateUser,
        sendPasswordResetOtp,
        updateProfile,
        changePassword,
    };
};