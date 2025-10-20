const bcrypt = require('bcryptjs');
const User = require('../models/User');

/**
 * @desc    Lấy thông tin profile người dùng
 * @route   GET /api/users/profile
 * @access  Private
 */
const getProfile = async (req, res) => {
  try {
    const user = await User.findById(req.user._id);

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng',
      });
    }

    res.json({
      success: true,
      user: {
        id: user._id,
        name: user.name,
        email: user.email,
        certificates: user.certificates,
      },
    });
  } catch (error) {
    console.error('Get profile error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

/**
 * @desc    Cập nhật tên hiển thị
 * @route   PUT /api/users/profile
 * @access  Private
 */
const updateProfile = async (req, res) => {
  try {
    const { name } = req.body;

    const user = await User.findById(req.user._id);

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng',
      });
    }

    // Cập nhật tên
    user.name = name;
    await user.save();

    res.json({
      success: true,
      message: 'Cập nhật thông tin thành công',
      user: {
        id: user._id,
        name: user.name,
        email: user.email,
        certificates: user.certificates,
      },
    });
  } catch (error) {
    console.error('Update profile error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

/**
 * @desc    Đổi mật khẩu
 * @route   PUT /api/users/password
 * @access  Private
 */
const changePassword = async (req, res) => {
  try {
    const { currentPassword, newPassword } = req.body;

    // Lấy user với password
    const user = await User.findById(req.user._id).select('+password');

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng',
      });
    }

    // Kiểm tra mật khẩu hiện tại
    const isMatch = await bcrypt.compare(currentPassword, user.password);

    if (!isMatch) {
      return res.status(401).json({
        success: false,
        message: 'Mật khẩu hiện tại không chính xác',
      });
    }

    // Mã hóa mật khẩu mới
    const salt = await bcrypt.genSalt(10);
    const hashedPassword = await bcrypt.hash(newPassword, salt);

    // Cập nhật mật khẩu
    user.password = hashedPassword;
    await user.save();

    res.json({
      success: true,
      message: 'Đổi mật khẩu thành công',
    });
  } catch (error) {
    console.error('Change password error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

/**
 * @desc    Thêm certificate mới
 * @route   POST /api/users/certificates
 * @access  Private
 */
const addCertificate = async (req, res) => {
  try {
    const { certificateUrl } = req.body;

    if (!certificateUrl) {
      return res.status(400).json({
        success: false,
        message: 'URL certificate không được để trống',
      });
    }

    const user = await User.findById(req.user._id);

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng',
      });
    }

    // Thêm certificate
    user.certificates.push(certificateUrl);
    await user.save();

    res.json({
      success: true,
      message: 'Thêm certificate thành công',
      certificates: user.certificates,
    });
  } catch (error) {
    console.error('Add certificate error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

/**
 * @desc    Xóa certificate
 * @route   DELETE /api/users/certificates/:index
 * @access  Private
 */
const deleteCertificate = async (req, res) => {
  try {
    const { index } = req.params;

    const user = await User.findById(req.user._id);

    if (!user) {
      return res.status(404).json({
        success: false,
        message: 'Không tìm thấy người dùng',
      });
    }

    // Kiểm tra index hợp lệ
    if (index < 0 || index >= user.certificates.length) {
      return res.status(400).json({
        success: false,
        message: 'Index không hợp lệ',
      });
    }

    // Xóa certificate
    user.certificates.splice(index, 1);
    await user.save();

    res.json({
      success: true,
      message: 'Xóa certificate thành công',
      certificates: user.certificates,
    });
  } catch (error) {
    console.error('Delete certificate error:', error);
    res.status(500).json({
      success: false,
      message: 'Đã có lỗi xảy ra',
      error: error.message,
    });
  }
};

module.exports = {
  getProfile,
  updateProfile,
  changePassword,
  addCertificate,
  deleteCertificate,
};