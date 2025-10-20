const express = require('express');
const router = express.Router();
const {
  getProfile,
  updateProfile,
  changePassword,
  addCertificate,
  deleteCertificate,
} = require('../controllers/userController');
const { protect } = require('../middleware/auth');
const {
  updateProfileValidation,
  changePasswordValidation,
  validate,
} = require('../utils/validators');

// Tất cả routes trong file này đều yêu cầu xác thực
router.use(protect);

// @route   GET /api/users/profile
router.get('/profile', getProfile);

// @route   PUT /api/users/profile
router.put('/profile', updateProfileValidation, validate, updateProfile);

// @route   PUT /api/users/password
router.put('/password', changePasswordValidation, validate, changePassword);

// @route   POST /api/users/certificates
router.post('/certificates', addCertificate);

// @route   DELETE /api/users/certificates/:index
router.delete('/certificates/:index', deleteCertificate);

module.exports = router;/**
 * @desc    Đặt lại mật khẩu
 * @route   POST /api/auth/reset-password
 * @access  Public
 */ 