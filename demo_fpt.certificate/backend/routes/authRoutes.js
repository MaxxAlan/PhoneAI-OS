const express = require('express');
const router = express.Router();
const {
  register,
  verifyOtp,
  login,
  forgotPassword,
  resetPassword,
} = require('../controllers/authController');
const {
  registerValidation,
  loginValidation,
  verifyOtpValidation,
  forgotPasswordValidation,
  validate,
} = require('../utils/validators');

// @route   POST /api/auth/register
router.post('/register', registerValidation, validate, register);

// @route   POST /api/auth/verify
router.post('/verify', verifyOtpValidation, validate, verifyOtp);

// @route   POST /api/auth/login
router.post('/login', loginValidation, validate, login);

// @route   POST /api/auth/forgot-password
router.post('/forgot-password', forgotPasswordValidation, validate, forgotPassword);

// @route   POST /api/auth/reset-password
router.post('/reset-password', resetPassword);

module.exports = router;