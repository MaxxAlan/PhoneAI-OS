const bcrypt = require('bcryptjs');
const jwt = require('jsonwebtoken');
const User = require('../models/User');

/**
 * Tạo JWT token
 */
const generateToken = (id) => {
  return jwt.sign({ id }, process.env.JWT_SECRET, {
    expiresIn: '30d',
  });
};

/**
 * Tạo mã OTP ngẫu nhiên 6 chữ số
 */
const generateOTP = () => {
  return Math.floor(100000 + Math.random() * 900000).toString();
};

/**
 * @desc    Đăng ký người dùng mới
 * @route   POST /api/auth/register
 * @access  Public
 */
const register = async (req, res) => {
  try {
    const { name, email, password } = req.body;

    // Kiểm tra email đã tồn tại chưa
    const userExists = await User.findOne({ email });
    if (userExists) {
      return res.status(400).json({
        success: false,
        message: 'Email này đã được sử dụng',
      });
    }

    // Mã hóa mật khẩu
    const salt = await bcrypt.genSalt(10);
    const hashedPassword = await bcrypt.hash(password, salt);

    // Tạo OTP và thời gian hết hạn (10 phút)
    const otp = generateOTP();
    const otpExpires = new Date(Date.now() + 10 * 60 * 1000);

    // Tạo người dùng mới (chưa xác thực)
    const user = await User.create({
      name,
      email,
      password: hashedPassword,
      otp,
      otpExpires,
      isVerified: false,
    });

    // Log OTP để tiện development (trong production nên gửi qua email/Discord)
    console.log(`\n🔐 OTP cho ${email}: ${otp}`);
    console.log(`⏰ Hết hạn lúc: ${otpExpires.toLocaleString('vi-VN')}\n`);

    res.status(200).json({
      success: true,
      message: 'OTP đã được gửi. Vui lòng kiểm tra và xác minh.',
      otp: process.env.NODE_ENV === 'development' ? otp : undefined, // Chỉ trả về OTP trong môi trường dev
    });
  } catch (error) {
    console.error('Register error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra khi đăng ký',
      error: error.message,
    });
  }
};

/**
 * @desc    Xác minh OTP và kích hoạt tài khoản
 * @route   POST /api/auth/verify
 * @access  Public
 */
const verifyOtp = async (req, res) => {
  try {
    const { email, otp } = req.body;

    // Tìm user với email và lấy cả trường otp, otpExpires
    const user = await User.findOne({ email }).select('+otp +otpExpires');

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng với email này',
      });
    }

    // Kiểm tra xem user đã được verify chưa
    if (user.isVerified) {
      return res.status(400).json({
        success: false,
        message: 'Tài khoản đã được xác minh trước đó',
      });
    }

    // Kiểm tra OTP
    if (!user.otp || user.otp !== otp) {
      return res.status(400).json({
        success: false,
        message: 'Mã OTP không chính xác',
      });
    }

    // Kiểm tra OTP đã hết hạn chưa
    if (user.otpExpires < new Date()) {
      return res.status(400).json({
        success: false,
        message: 'Mã OTP đã hết hạn. Vui lòng đăng ký lại.',
      });
    }

    // Xác minh thành công - xóa OTP và đánh dấu đã verify
    user.otp = undefined;
    user.otpExpires = undefined;
    user.isVerified = true;
    await user.save();

    // Tạo token
    const token = generateToken(user._id);

    // Trả về thông tin user (không bao gồm password)
    const userResponse = {
      id: user._id,
      name: user.name,
      email: user.email,
      certificates: user.certificates,
    };

    res.json({
      success: true,
      message: 'Xác minh thành công',
      token,
      user: userResponse,
    });
  } catch (error) {
    console.error('Verify OTP error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra khi xác minh',
      error: error.message,
    });
  }
};

/**
 * @desc    Đăng nhập người dùng
 * @route   POST /api/auth/login
 * @access  Public
 */
const login = async (req, res) => {
  try {
    const { email, password } = req.body;

    // Tìm user và lấy cả password
    const user = await User.findOne({ email }).select('+password');

    if (!user) {
      return res.status(401).json({
        success: false,
        message: 'Email hoặc mật khẩu không đúng',
      });
    }

    // Kiểm tra xem user đã verify chưa
    if (!user.isVerified) {
      return res.status(401).json({
        success: false,
        message: 'Tài khoản chưa được xác minh. Vui lòng kiểm tra email và xác minh OTP.',
      });
    }

    // So sánh mật khẩu
    const isMatch = await bcrypt.compare(password, user.password);

    if (!isMatch) {
      return res.status(401).json({
        success: false,
        message: 'Email hoặc mật khẩu không đúng',
      });
    }

    // Tạo token
    const token = generateToken(user._id);

    // Trả về thông tin user
    const userResponse = {
      id: user._id,
      name: user.name,
      email: user.email,
      certificates: user.certificates,
    };

    res.json({
      success: true,
      message: 'Đăng nhập thành công',
      token,
      user: userResponse,
    });
  } catch (error) {
    console.error('Login error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra khi đăng nhập',
      error: error.message,
    });
  }
};

/**
 * @desc    Gửi OTP để đặt lại mật khẩu
 * @route   POST /api/auth/forgot-password
 * @access  Public
 */
const forgotPassword = async (req, res) => {
  try {
    const { email } = req.body;

    // Tìm user
    const user = await User.findOne({ email });

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy tài khoản nào với email này',
      });
    }

    // Tạo OTP và thời gian hết hạn
    const otp = generateOTP();
    const otpExpires = new Date(Date.now() + 10 * 60 * 1000);

    user.otp = otp;
    user.otpExpires = otpExpires;
    await user.save();

    // Log OTP
    console.log(`\n🔐 OTP đặt lại mật khẩu cho ${email}: ${otp}`);
    console.log(`⏰ Hết hạn lúc: ${otpExpires.toLocaleString('vi-VN')}\n`);

    res.json({
      success: true,
      message: 'OTP đã được gửi để đặt lại mật khẩu',
      otp: process.env.NODE_ENV === 'development' ? otp : undefined,
    });
  } catch (error) {
    console.error('Forgot password error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

/**
 * @desc    Xác minh OTP và đặt lại mật khẩu
 * @route   POST /api/auth/reset-password
 * @access  Public
 */
const resetPassword = async (req, res) => {
  try {
    const { email, otp, newPassword } = req.body;

    // Tìm user
    const user = await User.findOne({ email }).select('+otp +otpExpires +password');

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng',
      });
    }

    // Kiểm tra OTP
    if (!user.otp || user.otp !== otp) {
      return res.status(400).json({
        success: false,
        message: 'Mã OTP không chính xác',
      });
    }

    // Kiểm tra OTP hết hạn
    if (user.otpExpires < new Date()) {
      return res.status(400).json({
        success: false,
        message: 'Mã OTP đã hết hạn',
      });
    }

    // Mã hóa mật khẩu mới
    const salt = await bcrypt.genSalt(10);
    const hashedPassword = await bcrypt.hash(newPassword, salt);

    // Cập nhật mật khẩu và xóa OTP
    user.password = hashedPassword;
    user.otp = undefined;
    user.otpExpires = undefined;
    await user.save();

    res.json({
      success: true,
      message: 'Đặt lại mật khẩu thành công',
    });
  } catch (error) {
    console.error('Reset password error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

module.exports = {
  register,
  verifyOtp,
  login,
  forgotPassword,
  resetPassword,
};