const { body, validationResult } = require('express-validator');

/**
 * Middleware để kiểm tra kết quả validation
 */
const validate = (req, res, next) => {
  const errors = validationResult(req);
  if (!errors.isEmpty()) {
    return res.status(400).json({
      success: false,
      errors: errors.array().map((err) => ({
        field: err.path,
        message: err.msg,
      })),
    });
  }
  next();
};

/**
 * Validation rules cho đăng ký
 */
const registerValidation = [
  body('name')
    .trim()
    .notEmpty()
    .withMessage('Tên không được để trống')
    .isLength({ min: 2 })
    .withMessage('Tên phải có ít nhất 2 ký tự'),
  body('email')
    .trim()
    .notEmpty()
    .withMessage('Email không được để trống')
    .isEmail()
    .withMessage('Email không hợp lệ')
    .normalizeEmail(),
  body('password')
    .notEmpty()
    .withMessage('Mật khẩu không được để trống')
    .isLength({ min: 4 })
    .withMessage('Mật khẩu phải có ít nhất 4 ký tự'),
];

/**
 * Validation rules cho đăng nhập
 */
const loginValidation = [
  body('email')
    .trim()
    .notEmpty()
    .withMessage('Email không được để trống')
    .isEmail()
    .withMessage('Email không hợp lệ')
    .normalizeEmail(),
  body('password').notEmpty().withMessage('Mật khẩu không được để trống'),
];

/**
 * Validation rules cho xác minh OTP
 */
const verifyOtpValidation = [
  body('email')
    .trim()
    .notEmpty()
    .withMessage('Email không được để trống')
    .isEmail()
    .withMessage('Email không hợp lệ')
    .normalizeEmail(),
  body('otp')
    .trim()
    .notEmpty()
    .withMessage('OTP không được để trống')
    .isLength({ min: 6, max: 6 })
    .withMessage('OTP phải có 6 chữ số')
    .isNumeric()
    .withMessage('OTP chỉ chứa số'),
];

/**
 * Validation rules cho quên mật khẩu
 */
const forgotPasswordValidation = [
  body('email')
    .trim()
    .notEmpty()
    .withMessage('Email không được để trống')
    .isEmail()
    .withMessage('Email không hợp lệ')
    .normalizeEmail(),
];

/**
 * Validation rules cho đổi mật khẩu
 */
const changePasswordValidation = [
  body('currentPassword')
    .notEmpty()
    .withMessage('Mật khẩu hiện tại không được để trống'),
  body('newPassword')
    .notEmpty()
    .withMessage('Mật khẩu mới không được để trống')
    .isLength({ min: 4 })
    .withMessage('Mật khẩu mới phải có ít nhất 4 ký tự'),
];

/**
 * Validation rules cho cập nhật profile
 */
const updateProfileValidation = [
  body('name')
    .trim()
    .notEmpty()
    .withMessage('Tên không được để trống')
    .isLength({ min: 2 })
    .withMessage('Tên phải có ít nhất 2 ký tự'),
];

module.exports = {
  validate,
  registerValidation,
  loginValidation,
  verifyOtpValidation,
  forgotPasswordValidation,
  changePasswordValidation,
  updateProfileValidation,
};