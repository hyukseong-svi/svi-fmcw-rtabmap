/*
Copyright (c) 2010-2016, Mathieu Labbe - IntRoLab - Universite de Sherbrooke
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of the Universite de Sherbrooke nor the
      names of its contributors may be used to endorse or promote products
      derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/

#ifndef UTIL3D_HPP_
#define UTIL3D_HPP_

#include <rtabmap/core/util3d_transforms.h>

// FMCW UPDATES
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <limits>

namespace rtabmap{
namespace util3d{

// FMCW UPDATES
template<typename ValueT>
float readPointCloudField(const std::uint8_t * data, bool bigEndian)
{
	ValueT value;
	std::memcpy(&value, data, sizeof(ValueT));
	const std::uint16_t endianTest = 1;
	const bool hostBigEndian = *reinterpret_cast<const std::uint8_t *>(&endianTest) == 0;
	if(hostBigEndian != bigEndian)
	{
		std::uint8_t * bytes = reinterpret_cast<std::uint8_t *>(&value);
		std::reverse(bytes, bytes + sizeof(ValueT));
	}
	return static_cast<float>(value);
}

inline bool isSupportedPointCloudFieldType(std::uint8_t datatype)
{
	return datatype >= pcl::PCLPointField::INT8 &&
			datatype <= pcl::PCLPointField::FLOAT64;
}

inline float readPointCloudFieldAsFloat(
		const std::uint8_t * data,
		std::uint8_t datatype,
		bool bigEndian)
{
	switch(datatype)
	{
	case pcl::PCLPointField::INT8: return readPointCloudField<std::int8_t>(data, bigEndian);
	case pcl::PCLPointField::UINT8: return readPointCloudField<std::uint8_t>(data, bigEndian);
	case pcl::PCLPointField::INT16: return readPointCloudField<std::int16_t>(data, bigEndian);
	case pcl::PCLPointField::UINT16: return readPointCloudField<std::uint16_t>(data, bigEndian);
	case pcl::PCLPointField::INT32: return readPointCloudField<std::int32_t>(data, bigEndian);
	case pcl::PCLPointField::UINT32: return readPointCloudField<std::uint32_t>(data, bigEndian);
	case pcl::PCLPointField::FLOAT32: return readPointCloudField<float>(data, bigEndian);
	case pcl::PCLPointField::FLOAT64: return readPointCloudField<double>(data, bigEndian);
	default: return std::numeric_limits<float>::quiet_NaN();
	}
}

template<typename PointCloud2T>
LaserScan laserScanFromPointCloud(const PointCloud2T & cloud, bool filterNaNs, bool is2D, const Transform & transform)
{
	if(cloud.data.empty())
	{
		return LaserScan();
	}
	//determine the output type
// FMCW UPDATES
	int fieldStates[20] = {0}; // xyz, normals, rgb, intensity, time, ring, and FMCW fields
#if PCL_VERSION_COMPARE(>=, 1, 10, 0)
// FMCW UPDATES
	std::uint32_t fieldOffsets[20] = {0};
#else
// FMCW UPDATES
	pcl::uint32_t fieldOffsets[20] = {0};
#endif
// FMCW UPDATES
	std::uint8_t fieldTypes[20] = {0};
	for(unsigned int i=0; i<cloud.fields.size(); ++i)
	{
		if(cloud.fields[i].name.compare("x") == 0)
		{
			fieldStates[0] = 1;
			fieldOffsets[0] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("y") == 0)
		{
			fieldStates[1] = 1;
			fieldOffsets[1] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("z") == 0 && !is2D)
		{
			fieldStates[2] = 1;
			fieldOffsets[2] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("normal_x") == 0)
		{
			fieldStates[3] = 1;
			fieldOffsets[3] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("normal_y") == 0)
		{
			fieldStates[4] = 1;
			fieldOffsets[4] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("normal_z") == 0)
		{
			fieldStates[5] = 1;
			fieldOffsets[5] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("rgb") == 0 || cloud.fields[i].name.compare("rgba") == 0)
		{
			fieldStates[6] = 1;
			fieldOffsets[6] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("intensity") == 0)
		{
// FMCW UPDATES
			if(cloud.fields[i].count != 1 || !isSupportedPointCloudFieldType(cloud.fields[i].datatype))
			{
				static bool warningShown = false;
				if(!warningShown)
				{
					UWARN("The input scan cloud has an \"intensity\" field "
// FMCW UPDATES
							"with unsupported datatype %d or count %u. Intensity will be ignored. "
							"This message is only shown once.", cloud.fields[i].datatype, cloud.fields[i].count);
					warningShown = true;
				}
				continue;
			}
// FMCW UPDATES
			fieldStates[cloud.fields[i].datatype == pcl::PCLPointField::FLOAT32 ? 7 : 19] = 1;
			fieldOffsets[cloud.fields[i].datatype == pcl::PCLPointField::FLOAT32 ? 7 : 19] = cloud.fields[i].offset;
			fieldTypes[cloud.fields[i].datatype == pcl::PCLPointField::FLOAT32 ? 7 : 19] = cloud.fields[i].datatype;
		}
// FMCW UPDATES
		else if(cloud.fields[i].name.compare("time") == 0 ||
				cloud.fields[i].name.compare("t_offset") == 0)
		{
			if(cloud.fields[i].datatype != pcl::PCLPointField::FLOAT32)
			{
				static bool warningShown = false;
				if(!warningShown)
				{
					UWARN("The input scan cloud has an \"time\" field "
							"but the datatype (%d) is not supported. Time will be ignored. "
							"This message is only shown once.", cloud.fields[i].datatype);
					warningShown = true;
				}
				continue;
			}

			fieldStates[8] = 1;
			fieldOffsets[8] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("ring") == 0)
		{
			if(cloud.fields[i].datatype != pcl::PCLPointField::UINT16)
			{
				static bool warningShown = false;
				if(!warningShown)
				{
					UWARN("The input scan cloud has an \"ring\" field "
							"but the datatype (%d) is not supported. Ring will be ignored. "
							"This message is only shown once.", cloud.fields[i].datatype);
					warningShown = true;
				}
				continue;
			}

			fieldStates[9] = 1;
			fieldOffsets[9] = cloud.fields[i].offset;
		}
// FMCW UPDATES
		else if(cloud.fields[i].name.compare("radial_velocity") == 0 ||
				cloud.fields[i].name.compare("velocity") == 0 ||
				cloud.fields[i].name.compare("co_polarization") == 0 ||
				cloud.fields[i].name.compare("power_co") == 0 ||
				cloud.fields[i].name.compare("cross_polarization") == 0 ||
				cloud.fields[i].name.compare("power_cross") == 0)
		{
			const std::string & fieldName = cloud.fields[i].name;
			const int fieldIndex = fieldName.compare("radial_velocity") == 0 || fieldName.compare("velocity") == 0 ? 10 :
					(fieldName.compare("co_polarization") == 0 || fieldName.compare("power_co") == 0 ? 11 : 12);
			if(cloud.fields[i].datatype != pcl::PCLPointField::FLOAT32)
			{
				UWARN("The input scan cloud field \"%s\" has unsupported datatype %d; FMCW metadata will be ignored.",
						cloud.fields[i].name.c_str(), cloud.fields[i].datatype);
				continue;
			}
			fieldStates[fieldIndex] = 1;
			fieldOffsets[fieldIndex] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("radial_velocity_ego_compensated") == 0 &&
				cloud.fields[i].datatype == pcl::PCLPointField::UINT8)
		{
			fieldStates[13] = 1;
			fieldOffsets[13] = cloud.fields[i].offset;
		}
		else if(cloud.fields[i].name.compare("CPR") == 0 ||
				cloud.fields[i].name.compare("psi") == 0 ||
				cloud.fields[i].name.compare("snr") == 0 ||
				cloud.fields[i].name.compare("azimuth") == 0 ||
				cloud.fields[i].name.compare("elevation") == 0)
		{
			const std::string & fieldName = cloud.fields[i].name;
			const int fieldIndex = fieldName == "CPR" ? 14 :
					(fieldName == "psi" ? 15 :
					(fieldName == "snr" ? 16 :
					(fieldName == "azimuth" ? 17 : 18)));
			if(cloud.fields[i].count != 1 || !isSupportedPointCloudFieldType(cloud.fields[i].datatype))
			{
				UWARN("The input scan cloud field \"%s\" has unsupported datatype %d; FMCW metadata will be ignored.",
						cloud.fields[i].name.c_str(), cloud.fields[i].datatype);
				continue;
			}
			fieldStates[fieldIndex] = 1;
			fieldOffsets[fieldIndex] = cloud.fields[i].offset;
			fieldTypes[fieldIndex] = cloud.fields[i].datatype;
		}
		else
		{
			UDEBUG("Ignoring \"%s\" field", cloud.fields[i].name.c_str());
		}
	}
	if(fieldStates[0]==0 || fieldStates[1]==0)
	{
		//should have at least x and y set
		UERROR("Cloud has not corresponding fields to laser scan!");
		return LaserScan();
	}

	bool hasNormals = fieldStates[3] || fieldStates[4] || fieldStates[5];
	bool hasIntensity = fieldStates[7];
	bool hasRGB = !hasIntensity&&fieldStates[6];
	bool hasTime = hasIntensity&&fieldStates[8];
	bool hasRing = hasIntensity&&fieldStates[9];
	bool is3D = fieldStates[0] && fieldStates[1] && fieldStates[2];
// FMCW UPDATES
	bool hasFMCW = is3D && fieldStates[8] && fieldStates[10] &&
			fieldStates[11] && fieldStates[12];
	bool hasFMCWExtended = hasFMCW &&
			(fieldStates[7] || fieldStates[19] || fieldStates[15] ||
			 fieldStates[16] || fieldStates[17] || fieldStates[18]);

	LaserScan::Format format;
	int outputNormalOffset = 0;
	if(is3D)
	{
// FMCW UPDATES
		if(hasFMCW)
		{
			format = hasFMCWExtended ?
					(fieldStates[13] ? LaserScan::kXYZFMCWExtendedDeskewed : LaserScan::kXYZFMCWExtended) :
					(fieldStates[13] ? LaserScan::kXYZFMCWDeskewed : LaserScan::kXYZFMCW);
		}
		else if(hasNormals && hasIntensity)
		{
			format = LaserScan::kXYZINormal;
			outputNormalOffset = 4;
		}
		else if(hasNormals && !hasIntensity && !hasRGB)
		{
			format = LaserScan::kXYZNormal;
			outputNormalOffset = 3;
		}
		else if(hasNormals && hasRGB)
		{
			format = LaserScan::kXYZRGBNormal;
			outputNormalOffset = 4;
		}
		else if(!hasNormals && hasIntensity)
		{
			if(hasTime && hasRing)
			{
				format = LaserScan::kXYZIRT;
			}
			else if(hasTime)
			{
				format = LaserScan::kXYZIT;
			}
			else
			{
				format = LaserScan::kXYZI;
			}
		}
		else if(!hasNormals && hasRGB)
		{
			format = LaserScan::kXYZRGB;
		}
		else
		{
			format = LaserScan::kXYZ;
		}
	}
	else
	{
		if(hasNormals && hasIntensity)
		{
			format = LaserScan::kXYINormal;
			outputNormalOffset = 3;
		}
		else if(hasNormals && !hasIntensity)
		{
			format = LaserScan::kXYNormal;
			outputNormalOffset = 2;
		}
		else if(!hasNormals && hasIntensity)
		{
			format = LaserScan::kXYI;
		}
		else
		{
			format = LaserScan::kXY;
		}
	}

	UASSERT(cloud.data.size()/cloud.point_step == (uint32_t)cloud.height*cloud.width);
	cv::Mat laserScan = cv::Mat(1, (int)cloud.data.size()/cloud.point_step, CV_32FC(LaserScan::channels(format)));

	bool transformValid = !transform.isNull() && !transform.isIdentity();
	Transform transformRot;
	if(transformValid)
	{
		transformRot = transform.rotation();
	}
	int oi=0;
	UASSERT(cloud.height == 1 || cloud.row_step != 0);
	for (uint32_t row = 0; row < (uint32_t)cloud.height; ++row)
	{
		const uint8_t* row_data = &cloud.data[row * cloud.row_step];
		for (uint32_t col = 0; col < (uint32_t)cloud.width; ++col)
		{
			const uint8_t* msg_data = row_data + col * cloud.point_step;

			float * ptr = laserScan.ptr<float>(0, oi);

			bool valid = true;
			if(laserScan.channels() == 2)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]);
			}
			else if(laserScan.channels() == 3)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				if(format == LaserScan::kXYI)
				{
					ptr[2] = *(float*)(msg_data + fieldOffsets[7]);
				}
				else // XYZ
				{
					ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
					valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]);
				}
			}
			else if(laserScan.channels() == 4)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
				if(format == LaserScan::kXYZI)
				{
					ptr[3] = *(float*)(msg_data + fieldOffsets[7]);
				}
				else // XYZRGB
				{
#if PCL_VERSION_COMPARE(>=, 1, 10, 0)
					std::uint8_t b=*(msg_data + fieldOffsets[6]);
					std::uint8_t g=*(msg_data + fieldOffsets[6]+1);
					std::uint8_t r=*(msg_data + fieldOffsets[6]+2);
#else
					pcl::uint8_t b=*(msg_data + fieldOffsets[6]);
					pcl::uint8_t g=*(msg_data + fieldOffsets[6]+1);
					pcl::uint8_t r=*(msg_data + fieldOffsets[6]+2);
#endif
					int * ptrInt = (int*)ptr;
					ptrInt[3] = int(b) | (int(g) << 8) | (int(r) << 16);
				}
				valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]);
			}
			else if(laserScan.channels() == 5)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				if(format == LaserScan::kXYZIT)
				{
					ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
					ptr[3] = *(float*)(msg_data + fieldOffsets[7]);
					ptr[4] = *(float*)(msg_data + fieldOffsets[8]);
				}
				else // kXYNormal
				{
					ptr[2] = *(float*)(msg_data + fieldOffsets[3]);
					ptr[3] = *(float*)(msg_data + fieldOffsets[4]);
					ptr[4] = *(float*)(msg_data + fieldOffsets[5]);
				}
				valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]) && uIsFinite(ptr[3]) && uIsFinite(ptr[4]);
			}
			else if(laserScan.channels() == 6)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				if(format == LaserScan::kXYZIRT)
				{
					ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
					ptr[3] = *(float*)(msg_data + fieldOffsets[7]);
					ptr[4] = float(*(unsigned short*)(msg_data + fieldOffsets[9])); // Convert 16U to float
					ptr[5] = *(float*)(msg_data + fieldOffsets[8]);
				}
				else // with normal
				{
					if(format == LaserScan::kXYINormal)
					{
						ptr[2] = *(float*)(msg_data + fieldOffsets[7]);
					}
					else // XYZNormal
					{
						ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
					}
					ptr[3] = *(float*)(msg_data + fieldOffsets[3]);
					ptr[4] = *(float*)(msg_data + fieldOffsets[4]);
					ptr[5] = *(float*)(msg_data + fieldOffsets[5]);
				}
				valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]) && uIsFinite(ptr[3]) && uIsFinite(ptr[4]) &&  uIsFinite(ptr[5]);
			}
			else if(laserScan.channels() == 7)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
// FMCW UPDATES
				if(format == LaserScan::kXYZFMCW)
				{
// FMCW UPDATES
					ptr[3] = *(float*)(msg_data + fieldOffsets[8]);
					ptr[4] = *(float*)(msg_data + fieldOffsets[10]);
					ptr[5] = *(float*)(msg_data + fieldOffsets[11]);
					ptr[6] = *(float*)(msg_data + fieldOffsets[12]);
					valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]) &&
							uIsFinite(ptr[3]) && uIsFinite(ptr[4]) && uIsFinite(ptr[5]) && uIsFinite(ptr[6]);
				}
// FMCW UPDATES
				else
				{
// FMCW UPDATES
					if(format == LaserScan::kXYZINormal)
					{
						ptr[3] = *(float*)(msg_data + fieldOffsets[7]);
					}
					else // XYZRGBNormal
					{
#if PCL_VERSION_COMPARE(>=, 1, 10, 0)
// FMCW UPDATES
						std::uint8_t b=*(msg_data + fieldOffsets[6]);
						std::uint8_t g=*(msg_data + fieldOffsets[6]+1);
						std::uint8_t r=*(msg_data + fieldOffsets[6]+2);
#else
// FMCW UPDATES
						pcl::uint8_t b=*(msg_data + fieldOffsets[6]);
						pcl::uint8_t g=*(msg_data + fieldOffsets[6]+1);
						pcl::uint8_t r=*(msg_data + fieldOffsets[6]+2);
#endif
// FMCW UPDATES
						int * ptrInt = (int*)ptr;
						ptrInt[3] = int(b) | (int(g) << 8) | (int(r) << 16);
					}
					ptr[4] = *(float*)(msg_data + fieldOffsets[3]);
					ptr[5] = *(float*)(msg_data + fieldOffsets[4]);
					ptr[6] = *(float*)(msg_data + fieldOffsets[5]);
					valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]) &&
							uIsFinite(ptr[4]) && uIsFinite(ptr[5]) && uIsFinite(ptr[6]);
				}
// FMCW UPDATES
			}
			else if(laserScan.channels() == 13)
			{
				ptr[0] = *(float*)(msg_data + fieldOffsets[0]);
				ptr[1] = *(float*)(msg_data + fieldOffsets[1]);
				ptr[2] = *(float*)(msg_data + fieldOffsets[2]);
				ptr[3] = *(float*)(msg_data + fieldOffsets[8]);
				ptr[4] = *(float*)(msg_data + fieldOffsets[10]);
				ptr[5] = *(float*)(msg_data + fieldOffsets[11]);
				ptr[6] = *(float*)(msg_data + fieldOffsets[12]);
				const float co = ptr[5];
				const float cross = ptr[6];
				const float total = co + cross;
				ptr[7] = fieldStates[14] ?
						readPointCloudFieldAsFloat(msg_data + fieldOffsets[14], fieldTypes[14], cloud.is_bigendian) :
						(std::isfinite(co) && std::isfinite(cross) && std::isfinite(total) && total > 0.0f ?
								std::min(1.0f, std::max(0.0f, cross / total)) :
								std::numeric_limits<float>::quiet_NaN());
				ptr[8] = fieldStates[7] ?
						*(float*)(msg_data + fieldOffsets[7]) :
						(fieldStates[19] ?
								readPointCloudFieldAsFloat(msg_data + fieldOffsets[19], fieldTypes[19], cloud.is_bigendian) :
								std::numeric_limits<float>::quiet_NaN());
				ptr[9] = fieldStates[15] ? readPointCloudFieldAsFloat(msg_data + fieldOffsets[15], fieldTypes[15], cloud.is_bigendian) : std::numeric_limits<float>::quiet_NaN();
				ptr[10] = fieldStates[16] ? readPointCloudFieldAsFloat(msg_data + fieldOffsets[16], fieldTypes[16], cloud.is_bigendian) : std::numeric_limits<float>::quiet_NaN();
				ptr[11] = fieldStates[17] ? readPointCloudFieldAsFloat(msg_data + fieldOffsets[17], fieldTypes[17], cloud.is_bigendian) : std::numeric_limits<float>::quiet_NaN();
				ptr[12] = fieldStates[18] ? readPointCloudFieldAsFloat(msg_data + fieldOffsets[18], fieldTypes[18], cloud.is_bigendian) : std::numeric_limits<float>::quiet_NaN();
				valid = uIsFinite(ptr[0]) && uIsFinite(ptr[1]) && uIsFinite(ptr[2]) &&
						uIsFinite(ptr[3]) && uIsFinite(ptr[4]) && uIsFinite(ptr[5]) && uIsFinite(ptr[6]);
			}
			else
			{
				UFATAL("Cannot handle as many channels (%d)!", laserScan.channels());
			}

			if(!filterNaNs || valid)
			{
				if(valid && transformValid)
				{
// FMCW UPDATES
					cv::Point3f pt = util3d::transformPoint(cv::Point3f(ptr[0], ptr[1], is3D?ptr[2]:0), transform);
					ptr[0] = pt.x;
					ptr[1] = pt.y;
					if(is3D)
					{
						ptr[2] = pt.z;
					}
					if(hasNormals)
					{
						pt = util3d::transformPoint(cv::Point3f(ptr[outputNormalOffset], ptr[outputNormalOffset+1], ptr[outputNormalOffset+2]), transformRot);
						ptr[outputNormalOffset] = pt.x;
						ptr[outputNormalOffset+1] = pt.y;
						ptr[outputNormalOffset+2] = pt.z;
					}
				}

				++oi;
			}
		}
	}
	if(oi == 0)
	{
		return LaserScan();
	}
	return  LaserScan(laserScan(cv::Range::all(), cv::Range(0,oi)), 0, 0, format);
}

}
}

#endif /* UTIL3D_HPP_ */
